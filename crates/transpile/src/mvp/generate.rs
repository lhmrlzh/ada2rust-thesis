use std::collections::{HashMap, HashSet};

use proc_macro2::TokenStream;
use quote::quote;

use parser::mem::NodeId;
use parser::node::{AstNode, AstNodeKind};
use parser::parser::Parser;

use super::context::SemCtx;
use crate::mvp::mem::{SymbolEntry, TypeDescriptor};

/// 代码生成器：从 AST + SemCtx 生成 Rust TokenStream。
///
/// 只做格式映射，不做语义决策 —— 所有类型、名字、
/// 符号已在分析阶段决议完毕，生成阶段只读取 SemCtx。
pub struct CodeGenerator {
    macros: HashSet<String>,
    /// 变量名 → 类型名（用于生成转换代码）
    variable_types: HashMap<String, String>,
    /// 当前函数的返回类型（用于 return 语句包装）
    current_return_type: Option<String>,
    /// Ada 名 → Rust 名 映射缓存
    name_map: HashMap<String, String>,
}

/// 名称分类，用于决定映射策略
enum NameKind {
    Type,
    Variable,
    Function,
}

impl CodeGenerator {
    pub fn new() -> Self {
        Self {
            macros: HashSet::new(),
            variable_types: HashMap::new(),
            current_return_type: None,
            name_map: HashMap::new(),
        }
    }

    // ── 名称映射 ──────────────────────────────────

    fn mapped_name(&mut self, ada_name: &str, kind: NameKind) -> String {
        if let Some(mapped) = self.name_map.get(ada_name) {
            return mapped.clone();
        }
        let mapped = match kind {
            NameKind::Type => heck::ToUpperCamelCase::to_upper_camel_case(ada_name),
            NameKind::Variable | NameKind::Function => heck::ToSnakeCase::to_snake_case(ada_name),
        };
        self.name_map.insert(ada_name.to_string(), mapped.clone());
        mapped
    }

    /// 已知为类型的 Ada 名 → Rust 名
    fn map_type_name(&mut self, ada_name: &str) -> String {
        self.mapped_name(ada_name, NameKind::Type)
    }

    /// 变量/函数的 Ada 名 → Rust 名
    fn map_var_name(&mut self, ada_name: &str) -> String {
        self.mapped_name(ada_name, NameKind::Variable)
    }

    /// 查找类型描述符：同时支持 Ada 原名和映射后的名字
    fn lookup_descriptor<'a>(&self, ctx: &'a SemCtx, name: &str) -> Option<&'a TypeDescriptor> {
        if let Some(d) = ctx.descriptor_of(name) {
            return Some(d);
        }
        let ada_name = self.to_ada_name(name);
        if ada_name != name {
            ctx.descriptor_of(&ada_name)
        } else {
            None
        }
    }

    /// 将可能被映射的类型名还原为 Ada 名，用于 SemCtx 查找
    fn to_ada_name(&self, name: &str) -> String {
        self.name_map
            .iter()
            .find(|(_, mapped)| *mapped == name)
            .map(|(ada, _)| ada.clone())
            .unwrap_or_else(|| name.to_string())
    }

    // ── 注释提取 ──────────────────────────────────

    /// 从 node 自身收集 leading comments
    fn node_own_leading(&self, parser: &Parser, node: NodeId) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(meta) = parser.get_metadata(node) {
            for c in meta.leading_comments() {
                out.push(c.trim().to_string());
            }
        }
        out
    }

    fn node_comment_prefix(&self, parser: &Parser, node: NodeId) -> String {
        self.collect_subtree_leading_comments(parser, node)
            .iter()
            .map(|c| format!("// {}\n", c))
            .collect()
    }

    fn node_comment_suffix(&self, parser: &Parser, node: NodeId) -> String {
        if let Some(meta) = parser.get_metadata(node) {
            if let Some(c) = meta.trailing_inline() {
                return format!(" // {}", c.trim());
            }
        }
        String::new()
    }

    fn node_trailing_block(&self, parser: &Parser, node: NodeId) -> String {
        if let Some(meta) = parser.get_metadata(node) {
            let tb = meta.trailing_block();
            if !tb.is_empty() {
                return tb.iter().map(|c| format!("\n    // {}", c.trim())).collect::<Vec<_>>().join("");
            }
        }
        String::new()
    }

    /// 递归收集 node 及其"叶子"子节点（name, expression, condition 等）的所有 leading comments。
    /// 不会递归进入嵌套的语句列表（由各自的 generate_statements 处理，避免重复）。
    fn collect_subtree_leading_comments(&self, parser: &Parser, node: NodeId) -> Vec<String> {
        let mut all = Vec::new();
        let mut visited = HashSet::new();
        let mut seen = HashSet::new();
        self.collect_leading_recursive(parser, node, &mut all, &mut visited);
        // 去重（同一注释可能被 parser 挂载到多个节点上）
        all.retain(|c| seen.insert(c.clone()));
        all
    }

    fn collect_leading_recursive(
        &self,
        parser: &Parser,
        node: NodeId,
        all: &mut Vec<String>,
        visited: &mut HashSet<NodeId>,
    ) {
        if node.is_error_or_empty() || !visited.insert(node) {
            return;
        }
        // 收集本节点的 leading comments
        if let Some(meta) = parser.get_metadata(node) {
            for c in meta.leading_comments() {
                all.push(c.trim().to_string());
            }
        }
        // 递归进入"叶子"子节点（不进入语句列表以避免重复）
        if let Some(ast_node) = parser.get_node(node) {
            for child in Self::ast_leaf_children(ast_node) {
                self.collect_leading_recursive(parser, child, all, visited);
            }
        }
    }

    /// 返回 AstNode 的"叶子"子节点：name, expression, condition 等，
    /// 但不返回嵌套的语句序列（由各自的 generate_statements 处理）。
    fn ast_leaf_children(node: &AstNode) -> Vec<NodeId> {
        match node {
            AstNode::AssignmentStatement { name, expression } => vec![*name, *expression],
            AstNode::ProcedureCallStatement { name, parameter_associations } => {
                let mut v = vec![*name];
                v.extend(parameter_associations.iter().copied());
                v
            }
            AstNode::ObjectDeclaration { defining_identifier, object_definition, expression, .. } => {
                let mut v = vec![*defining_identifier, *object_definition];
                if !expression.is_empty() {
                    v.push(*expression);
                }
                v
            }
            AstNode::NumberDeclaration { defining_identifier, expression } => {
                vec![*defining_identifier, *expression]
            }
            AstNode::ReturnStatement { expression } => {
                if expression.is_empty() { vec![] } else { vec![*expression] }
            }
            AstNode::ExitStatement { name, condition, .. } => {
                let mut v = Vec::new();
                if !name.is_empty() { v.push(*name); }
                if !condition.is_empty() { v.push(*condition); }
                v
            }
            AstNode::ParameterSpecification { defining_identifier, parameter_type, .. } => {
                let mut v = vec![*defining_identifier];
                if !parameter_type.is_empty() { v.push(*parameter_type); }
                v
            }
            AstNode::FunctionCall { name, parameter_associations } => {
                let mut v = vec![*name];
                v.extend(parameter_associations.iter().copied());
                v
            }
            AstNode::LoopStatement { identifier, iteration_scheme, .. } => {
                let mut v = Vec::new();
                if !identifier.is_empty() { v.push(*identifier); }
                if !iteration_scheme.is_empty() { v.push(*iteration_scheme); }
                v
            }
            AstNode::LoopParameterSpecification { defining_identifier, discrete_subtype_definition, .. } => {
                vec![*defining_identifier, *discrete_subtype_definition]
            }
            AstNode::IfStatement { condition, .. } => {
                if condition.is_empty() { vec![] } else { vec![*condition] }
            }
            AstNode::CaseStatement { expression, .. } => vec![*expression],
            AstNode::FunctionSpecification { defining_unit_name, parameter_specifications, subtype_mark } => {
                let mut v = vec![*defining_unit_name];
                v.extend(parameter_specifications.iter().copied());
                if !subtype_mark.is_empty() { v.push(*subtype_mark); }
                v
            }
            AstNode::ProcedureSpecification { defining_unit_name, parameter_specifications } => {
                let mut v = vec![*defining_unit_name];
                v.extend(parameter_specifications.iter().copied());
                v
            }
            AstNode::IterationScheme { condition, loop_parameter_specification } => {
                let mut v = Vec::new();
                if !condition.is_empty() { v.push(*condition); }
                if !loop_parameter_specification.is_empty() { v.push(*loop_parameter_specification); }
                v
            }
            AstNode::ParameterAssociation { explicit_actual_parameter, .. } => {
                vec![*explicit_actual_parameter]
            }
            AstNode::AttributeReference { prefix, attribute_name: _, expression } => {
                let mut v = vec![*prefix];
                if !expression.is_empty() { v.push(*expression); }
                v
            }
            AstNode::SelectedComponent { prefix, .. } => vec![*prefix],
            AstNode::IndexedComponent { prefix, expressions } => {
                let mut v = vec![*prefix];
                v.extend(expressions.iter().copied());
                v
            }
            AstNode::SubtypeIndication { subtype_mark, constraint } => {
                let mut v = vec![*subtype_mark];
                if !constraint.is_empty() { v.push(*constraint); }
                v
            }
            AstNode::ComponentDeclaration { defining_identifier, component_definition, expression } => {
                let mut v = vec![*defining_identifier, *component_definition];
                if !expression.is_empty() { v.push(*expression); }
                v
            }
            AstNode::DerivedTypeDefinition { subtype_indication, .. } => {
                vec![*subtype_indication]
            }
            AstNode::EnumerationTypeDefinition { literals } => literals.clone(),
            AstNode::SignedIntegerTypeDefinition { low_bound, high_bound, .. } => {
                let mut v = Vec::new();
                if !low_bound.is_empty() { v.push(*low_bound); }
                if !high_bound.is_empty() { v.push(*high_bound); }
                v
            }
            AstNode::FloatingPointDefinition { digits_expression, real_range_specification, .. } => {
                let mut v = vec![*digits_expression];
                if !real_range_specification.is_empty() { v.push(*real_range_specification); }
                v
            }
            AstNode::ModularTypeDefinition { expression } => vec![*expression],
            AstNode::RangeConstraint { range_expression } => vec![*range_expression],
            AstNode::Range { low_bound, high_bound } => vec![*low_bound, *high_bound],
            AstNode::OpAdd { left_opnd, right_opnd }
            | AstNode::OpSubtract { left_opnd, right_opnd }
            | AstNode::OpMultiply { left_opnd, right_opnd }
            | AstNode::OpDivide { left_opnd, right_opnd }
            | AstNode::OpMod { left_opnd, right_opnd }
            | AstNode::OpRem { left_opnd, right_opnd }
            | AstNode::OpExpon { left_opnd, right_opnd }
            | AstNode::OpConcat { left_opnd, right_opnd }
            | AstNode::OpAnd { left_opnd, right_opnd }
            | AstNode::OpOr { left_opnd, right_opnd }
            | AstNode::OpXor { left_opnd, right_opnd }
            | AstNode::OpEq { left_opnd, right_opnd }
            | AstNode::OpNe { left_opnd, right_opnd }
            | AstNode::OpLt { left_opnd, right_opnd }
            | AstNode::OpLe { left_opnd, right_opnd }
            | AstNode::OpGt { left_opnd, right_opnd }
            | AstNode::OpGe { left_opnd, right_opnd } => vec![*left_opnd, *right_opnd],
            AstNode::OpAbs { right_opnd } | AstNode::OpNot { right_opnd } => vec![*right_opnd],
            _ => Vec::new(),
        }
    }

    // ── 入口 ──────────────────────────────────────

    pub fn generate_cunit(&mut self, parser: &Parser, ctx: &SemCtx, node: NodeId) -> String {
        if node.is_error_or_empty() {
            return String::new();
        }

        match parser.get_node(node).unwrap() {
            AstNode::CompilationUnit { context_items, unit, .. } => {
                // 收集 context items 上的注释（WithClause 等上面的 leading/trailing 注释）
                let context_comments: String = context_items
                    .iter()
                    .flat_map(|&ci| self.node_own_leading(parser, ci))
                    .map(|c| format!("// {}\n", c))
                    .collect();

                match parser.get_node(*unit).unwrap() {
                    AstNode::SubprogramBody { .. } => {
                        let body = self.generate_subprogram(parser, ctx, *unit);
                        if context_comments.is_empty() {
                            body
                        } else {
                            format!("{}\n{}", context_comments, body)
                        }
                    }
                    _ => todo!(),
                }
            }
            _ => unreachable!(),
        }
    }

    pub fn generate_subprogram(&mut self, parser: &Parser, ctx: &SemCtx, node: NodeId) -> String {
        if node.is_error_or_empty() {
            return String::new();
        }

        match parser.get_node(node).unwrap() {
            AstNode::SubprogramBody {
                specification,
                declarations,
                handled_statement_sequence,
                ..
            } => {
                // 收集 SubprogramBody 自身的 leading comments（如 procedure 前的注释）
                let body_leading = self.collect_subtree_leading_comments(parser, node);
                let body_prefix: String = body_leading.iter().map(|c| format!("// {}\n", c)).collect();

                let fn_sig = self.generate_fn_sig(parser, ctx, *specification);
                let fn_decl: Vec<String> = declarations
                    .iter()
                    .map(|&d| {
                        let prefix = self.node_comment_prefix(parser, d);
                        let suffix = self.node_comment_suffix(parser, d);
                        let code = self.generate_declaration(parser, ctx, d);
                        format!("{}{}{}", prefix, code, suffix)
                    })
                    .collect();
                let decl_block: String = fn_decl
                    .iter()
                    .map(|d| format!("    {}", d))
                    .collect::<Vec<_>>()
                    .join("\n");
                // 逐个生成语句并注入注释
                let body_parts: Vec<String> = if let AstNode::HandledSequenceOfStatements { statements, .. } =
                    parser.get_node(*handled_statement_sequence).unwrap()
                {
                    statements
                        .iter()
                        .copied()
                        .map(|s| {
                            let prefix = self.node_comment_prefix(parser, s);
                            let code = self.generate_statement(parser, ctx, s).to_string();
                            format!("{}{}", prefix, code)
                        })
                        .collect()
                } else {
                    let body_str = self
                        .generate_handled_statements(parser, ctx, *handled_statement_sequence)
                        .to_string();
                    body_str.lines().map(|l| l.to_string()).collect()
                };
                let body_block: String = body_parts
                    .iter()
                    .map(|l| format!("    {}", l))
                    .collect::<Vec<_>>()
                    .join("\n");

                // 收集 trailing_block 注释（end if/end loop 等闭合标记前的注释）
                let trailing = if let Some(meta) = parser.get_metadata(*handled_statement_sequence) {
                    let tb = meta.trailing_block();
                    if tb.is_empty() {
                        String::new()
                    } else {
                        tb.iter()
                            .map(|c| format!("    // {}\n", c.trim()))
                            .collect::<Vec<_>>()
                            .join("")
                    }
                } else {
                    String::new()
                };

                if decl_block.is_empty() {
                    format!("{}{} {{\n{}\n{}}}", body_prefix, fn_sig, body_block, trailing)
                } else {
                    format!("{}{} {{\n{}\n{}\n{}}}", body_prefix, fn_sig, decl_block, body_block, trailing)
                }
            }
            _ => todo!(),
        }
    }

    // ── 函数签名 ─────────────────────────────────

    fn generate_fn_sig(&mut self, parser: &Parser, ctx: &SemCtx, node: NodeId) -> String {
        let fn_name;
        let fn_params;
        let fn_return_type;
        let is_func;
        match parser.get_node(node).unwrap() {
            AstNode::ProcedureSpecification {
                defining_unit_name,
                parameter_specifications,
            } => {
                fn_name = *defining_unit_name;
                fn_params = parameter_specifications;
                fn_return_type = NodeId::EMPTY;
                is_func = false;
            }
            AstNode::FunctionSpecification {
                defining_unit_name,
                parameter_specifications,
                subtype_mark,
            } => {
                fn_name = *defining_unit_name;
                fn_params = parameter_specifications;
                fn_return_type = *subtype_mark;
                is_func = true;
            }
            _ => todo!("不支持的类型: {}", parser.get_node(node).unwrap().kind()),
        }

        let fn_name = self.generate_name(parser, ctx, fn_name);
        let fn_params: Vec<_> = fn_params
            .iter()
            .copied()
            .map(|n| match parser.get_node(n).unwrap() {
                AstNode::ParameterSpecification {
                    defining_identifier,
                    parameter_type,
                    ..
                } => {
                    let id = self.generate_name(parser, ctx, *defining_identifier);
                    let ty = self.generate_type(parser, ctx, *parameter_type);
                    // 记录参数类型，用于后续字面量包装
                    self.variable_types.insert(id.to_string(), ty.to_string());
                    quote! { #id: #ty }
                }
                _ => quote! { todo!() },
            })
            .collect();

        if is_func {
            let ret_ty = self.generate_type(parser, ctx, fn_return_type);
            self.current_return_type = Some(ret_ty.to_string());
            format!("fn {}({}) -> {}", fn_name, fn_params.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", "), ret_ty)
        } else {
            self.current_return_type = None;
            format!("fn {}({})", fn_name, fn_params.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", "))
        }
    }

    // ── 声明 ──────────────────────────────────────

    pub fn generate_declaration(&mut self, parser: &Parser, ctx: &SemCtx, node: NodeId) -> String {
        if node.is_error_or_empty() {
            return String::new();
        }

        match parser.get_node(node).unwrap() {
            AstNode::ObjectDeclaration {
                defining_identifier,
                object_definition,
                expression,
                aliased_present: _,
                constant_present: _,
            } => {
                let id = self.generate_name(parser, ctx, *defining_identifier);
                let id_str = id.to_string();
                let vtype = self.generate_type(parser, ctx, *object_definition);

                let type_name = vtype.to_string();
                if !type_name.is_empty() {
                    self.variable_types.insert(id_str.clone(), type_name.clone());
                }

                // 判别式初始化: S : Shape(Kind => Circle) → builder chain
                let discr_init = Self::extract_discriminant_init(parser, *object_definition);

                if !expression.is_error_or_empty() {
                    let val = self.generate_expression(parser, ctx, *expression);
                    let init = self.wrap_init_with_from(ctx, &type_name, val);
                    quote! { let mut #id: #vtype = #init; }.to_string()
                } else if !discr_init.is_empty() {
                    let builder_name = self.map_type_name(&type_name);
                    let builder =
                        proc_macro2::Ident::new(&format!("{builder_name}Builder"), proc_macro2::Span::call_site());
                    let setters: Vec<_> = discr_init
                        .iter()
                        .map(|(discr, val)| {
                            let mapped_discr = self.map_var_name(discr);
                            let di = proc_macro2::Ident::new(&mapped_discr, proc_macro2::Span::call_site());
                            let val_ts = if let Some(inner_ty) = Self::resolve_enum_type(ctx, val) {
                                let mapped_inner = self.map_type_name(&inner_ty);
                                let ti = proc_macro2::Ident::new(&mapped_inner, proc_macro2::Span::call_site());
                                let vi = proc_macro2::Ident::new(val, proc_macro2::Span::call_site());
                                quote! { #ti::#vi }
                            } else {
                                let vi = proc_macro2::Ident::new(val, proc_macro2::Span::call_site());
                                quote! { #vi }
                            };
                            quote! { .#di(#val_ts) }
                        })
                        .collect();
                    quote! { let mut #id: #vtype = #builder::default() #(#setters)* .build(); }.to_string()
                } else if let Some(TypeDescriptor::Record { discriminants, .. }) =
                    self.lookup_descriptor(ctx, &type_name)
                {
                    if discriminants.is_empty() {
                        quote! { let mut #id: #vtype = Default::default(); }.to_string()
                    } else {
                        let builder_name = self.map_type_name(&self.to_ada_name(&type_name));
                        let builder =
                            proc_macro2::Ident::new(&format!("{builder_name}Builder"), proc_macro2::Span::call_site());
                        quote! { let mut #id: #vtype = #builder::default().build(); }.to_string()
                    }
                } else if self
                    .lookup_descriptor(ctx, &type_name)
                    .is_some_and(|d| matches!(d, TypeDescriptor::NullRecord))
                {
                    quote! { let mut #id: #vtype = Default::default(); }.to_string()
                } else {
                    quote! { let mut #id: #vtype; }.to_string()
                }
            }
            AstNode::FullTypeDeclaration { .. }
            | AstNode::IncompleteTypeDeclaration { .. }
            | AstNode::PrivateTypeDeclaration { .. }
            | AstNode::PrivateExtensionDeclaration { .. } => self.generate_type_declaration(parser, ctx, node).to_string(),
            AstNode::SubtypeDeclaration {
                defining_identifier,
                subtype_indication,
            } => self.generate_subtype_declaration(parser, ctx, *defining_identifier, *subtype_indication).to_string(),
            // 前置声明：不生成代码
            AstNode::SubprogramDeclaration { .. } => String::new(),
            // 嵌套子程序体：
            AstNode::SubprogramBody {
                specification,
                declarations,
                handled_statement_sequence,
                ..
            } => {
                let fn_sig = self.generate_fn_sig(parser, ctx, *specification);
                let fn_decl: Vec<String> = declarations
                    .iter()
                    .map(|d| self.generate_declaration(parser, ctx, *d).to_string())
                    .collect();
                let fn_body = self.generate_handled_statements(parser, ctx, *handled_statement_sequence);
                let decl_str = fn_decl.join("\n    ");
                let result = if decl_str.is_empty() {
                    format!("{} {{\n{}\n}}", fn_sig, fn_body)
                } else {
                    format!("{} {{\n    {}\n{}\n}}", fn_sig, decl_str, fn_body)
                };
                result.parse().unwrap_or_else(|_| "todo!()".to_string())
            }
            _ => "todo!()".to_string(),
        }
    }

    fn generate_type_declaration(&mut self, parser: &Parser, ctx: &SemCtx, node: NodeId) -> TokenStream {
        if node.is_error_or_empty() {
            return quote! {};
        }

        match parser.get_node(node).unwrap() {
            AstNode::FullTypeDeclaration {
                defining_identifier,
                type_definition,
                ..
            } => {
                let id = self.generate_name(parser, ctx, *defining_identifier);
                let type_name = id.to_string();

                match self.lookup_descriptor(ctx, &type_name) {
                    Some(TypeDescriptor::Enumeration {
                        is_predefined: false, ..
                    }) => {
                        if let AstNode::EnumerationTypeDefinition { literals } =
                            parser.get_node(*type_definition).unwrap()
                        {
                            let name_ident = proc_macro2::Ident::new(&type_name, proc_macro2::Span::call_site());
                            let elems = literals.iter().copied().map(|n| match parser.get_node(n).unwrap() {
                                AstNode::DefiningIdentifier(name) => {
                                    let ident = proc_macro2::Ident::new(name, proc_macro2::Span::call_site());
                                    quote! { #ident }
                                }
                                AstNode::DefiningCharacterLiteral(c) => {
                                    let lit = proc_macro2::Literal::character(*c);
                                    quote! { #lit }
                                }
                                _ => unreachable!(),
                            });
                            let elems: Vec<_> = elems.collect();
                            let elems_str = elems.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ");
                            Self::format_macro_call(
                                "ada_runtime_macros :: define_enumeration",
                                vec![
                                    ("name", quote! { #name_ident }.to_string()),
                                    ("elems", format!("[{}]", elems_str)),
                                    ("representation", "u8".to_string()),
                                    ("crate_path", "ada_runtime".to_string()),
                                ],
                            )
                        } else {
                            quote! {}
                        }
                    }
                    Some(TypeDescriptor::Enumeration {
                        is_predefined: true, ..
                    }) => {
                        // 预定义枚举（如 Boolean）已在标准库中，不生成
                        quote! {}
                    }
                    Some(TypeDescriptor::SignedInteger {
                        low,
                        high,
                        inner,
                        is_predefined: false,
                        ..
                    }) => {
                        let name_ident = proc_macro2::Ident::new(&type_name, proc_macro2::Span::call_site());
                        let low_val = low.unwrap_or(i32::MIN as i64);
                        let high_val = high.unwrap_or(i32::MAX as i64);
                        Self::format_macro_call(
                            "ada_runtime_macros :: define_signed_integer",
                            vec![
                                ("name", quote! { #name_ident }.to_string()),
                                ("range", format!("[{}i64, {}i64]", low_val, high_val)),
                                ("inner_type", quote! { #inner }.to_string()),
                                ("crate_path", "ada_runtime".to_string()),
                            ],
                        )
                    }
                    Some(TypeDescriptor::FloatingPoint {
                        digits,
                        inner,
                        is_predefined: false,
                        ..
                    }) => {
                        let name_ident = proc_macro2::Ident::new(&type_name, proc_macro2::Span::call_site());
                        Self::format_macro_call(
                            "ada_runtime_macros :: define_floating_point",
                            vec![
                                ("name", quote! { #name_ident }.to_string()),
                                ("digits", quote! { #digits }.to_string()),
                                ("inner_type", quote! { #inner }.to_string()),
                                ("crate_path", "ada_runtime".to_string()),
                            ],
                        )
                    }
                    Some(TypeDescriptor::Array {
                        dim,
                        is_predefined: false,
                        ..
                    }) => {
                        if let AstNode::ConstrainedArrayDefinition {
                            component_definition, ..
                        } = parser.get_node(*type_definition).unwrap()
                        {
                            let comp_ty = self.generate_type(parser, ctx, *component_definition);
                            let name_ident = proc_macro2::Ident::new(&type_name, proc_macro2::Span::call_site());
                            Self::format_macro_call(
                                "ada_runtime_macros :: define_array",
                                vec![
                                    ("name", quote! { #name_ident }.to_string()),
                                    ("component_type", comp_ty.to_string()),
                                    ("dim", quote! { #dim }.to_string()),
                                    ("crate_path", "ada_runtime".to_string()),
                                ],
                            )
                        } else {
                            quote! {}
                        }
                    }
                    Some(TypeDescriptor::Record {
                        discriminants,
                        components,
                        is_predefined: false,
                        ..
                    }) => {
                        let name_ident = proc_macro2::Ident::new(&type_name, proc_macro2::Span::call_site());
                        let discr_types: HashMap<String, String> = Self::extract_discriminant_types(parser, node);
                        let mut params: Vec<(&str, String)> = vec![("name", quote! { #name_ident }.to_string())];
                        if !discriminants.is_empty() {
                            let discr_decls: Vec<_> = discriminants
                                .iter()
                                .map(|(n, _)| {
                                    let mapped_n = self.map_var_name(n);
                                    let ci = proc_macro2::Ident::new(&mapped_n, proc_macro2::Span::call_site());
                                    let ty_name = discr_types.get(n).cloned().unwrap_or_else(|| "Integer".into());
                                    let mapped_ty = self.map_type_name(&ty_name);
                                    let ti = proc_macro2::Ident::new(&mapped_ty, proc_macro2::Span::call_site());
                                    quote! { [#ci, #ti] }
                                })
                                .collect();
                            let s = discr_decls.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ");
                            params.push(("discriminants", format!("[{}]", s)));
                        }
                        if !components.is_empty() {
                            let comp_decls: Vec<_> = components
                                .iter()
                                .map(|(n, _)| {
                                    let mapped_n = self.map_var_name(n);
                                    let ci = proc_macro2::Ident::new(&mapped_n, proc_macro2::Span::call_site());
                                    quote! { [#ci, Integer] }
                                })
                                .collect();
                            let s = comp_decls.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ");
                            params.push(("components", format!("[{}]", s)));
                        }
                        let mapped_discr_types: HashMap<String, String> = discr_types
                            .iter()
                            .map(|(k, v)| (k.clone(), self.map_type_name(v)))
                            .collect();
                        if let Some(vp) = self.build_variant_part_str(parser, *type_definition, &mapped_discr_types) {
                            params.push(("variant_part", vp));
                        }
                        params.push(("crate_path", "ada_runtime".to_string()));
                        Self::format_macro_call("ada_runtime_macros :: define_record", params)
                    }
                    Some(TypeDescriptor::NullRecord) => {
                        let name_ident = proc_macro2::Ident::new(&type_name, proc_macro2::Span::call_site());
                        Self::format_macro_call(
                            "ada_runtime_macros :: define_record",
                            vec![
                                ("name", quote! { #name_ident }.to_string()),
                                ("components", "[]".to_string()),
                                ("crate_path", "ada_runtime".to_string()),
                            ],
                        )
                    }
                    Some(TypeDescriptor::Modular {
                        modulus,
                        inner,
                        is_predefined: false,
                        ..
                    }) => {
                        let name_ident = proc_macro2::Ident::new(&type_name, proc_macro2::Span::call_site());
                        Self::format_macro_call(
                            "ada_runtime_macros :: define_modular",
                            vec![
                                ("name", quote! { #name_ident }.to_string()),
                                ("modulus", quote! { #modulus }.to_string()),
                                ("inner_type", quote! { #inner }.to_string()),
                                ("crate_path", "ada_runtime".to_string()),
                            ],
                        )
                    }
                    _ => quote! {},
                }
            }
            _ => quote! {},
        }
    }

    fn generate_subtype_declaration(
        &mut self,
        parser: &Parser,
        ctx: &SemCtx,
        defining_identifier: NodeId,
        _subtype_indication: NodeId,
    ) -> TokenStream {
        let id = self.generate_name(parser, ctx, defining_identifier);
        let type_name = id.to_string();

        if let Some(TypeDescriptor::SignedInteger {
            low,
            high,
            base_type,
            is_predefined: false,
            ..
        }) = self.lookup_descriptor(ctx, &type_name)
        {
            let base_name = base_type;
            let low_val = low.unwrap_or(0);
            let high_val = high.unwrap_or(i32::MAX as i64);
            let name_ident = proc_macro2::Ident::new(&type_name, proc_macro2::Span::call_site());
            quote! {
                define_subtype! {
                    name = #name_ident,
                    type_path = #base_name,
                    type_from = #base_name,
                    type_kind = SignedInteger,
                    range = [#low_val, #high_val],
                    crate_path = ada_runtime,
                }
            }
        } else if let Some(TypeDescriptor::FloatingPoint {
            digits,
            base_type,
            is_predefined: false,
            ..
        }) = self.lookup_descriptor(ctx, &type_name)
        {
            let name_ident = proc_macro2::Ident::new(&type_name, proc_macro2::Span::call_site());
            quote! {
                define_subtype! {
                    name = #name_ident,
                    type_path = #base_type,
                    type_from = #base_type,
                    type_kind = FloatingPoint,
                    digits = #digits,
                    crate_path = ada_runtime,
                }
            }
        } else {
            quote! {}
        }
    }

    // ── 语句 ──────────────────────────────────────

    pub fn generate_handled_statements(&mut self, parser: &Parser, ctx: &SemCtx, node: NodeId) -> String {
        if node.is_error_or_empty() {
            return String::new();
        }

        if let AstNode::HandledSequenceOfStatements {
            statements,
            exception_handlers,
        } = parser.get_node(node).unwrap()
        {
            let stmts = self.generate_statements(parser, ctx, statements);

            if exception_handlers.is_empty() {
                return stmts.join("\n");
            }

            let handler_arms: Vec<_> = exception_handlers.iter().map(|&h| {
                if let AstNode::ExceptionHandler { exception_choices, statements: hstmts, .. } = parser.get_node(h).unwrap() {
                    let body_str = self.generate_statements(parser, ctx, hstmts).join(" ");
                    let patterns: Vec<_> = exception_choices.iter().map(|&c| {
                        if matches!(parser.get_node(c).unwrap(), AstNode::OthersChoice) {
                            format!("_ => {{ {}; true }}", body_str)
                        } else {
                            format!("{} => {{ {}; true }}", Self::node_text(parser, c), body_str)
                        }
                    }).collect();
                    patterns.join(" ")
                } else { "_ => {}".to_string() }
            }).collect();

            let stmts_str = stmts.join(" ");
            let handler_str = handler_arms.join(" ");
            format!("{{\n                let __result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {{\n                    {};\n                }}));\n                if let Err(ref __e) = __result {{\n                    let __handled = if let Some(__msg) = __e.downcast_ref::<&str>() {{\n                        match *__msg {{\n                            {}\n                            _ => false,\n                        }}\n                    }} else {{\n                        false\n                    }};\n                    if !__handled {{\n                        let __exc = __e.downcast_ref::<&str>().unwrap_or(&\"unknown\");\n                        std::panic::panic_any(*__exc);\n                    }}\n                }}\n            }}", stmts_str, handler_str)
        } else {
            unreachable!()
        }
    }

    fn generate_statements(&mut self, parser: &Parser, ctx: &SemCtx, nodes: &[NodeId]) -> Vec<String> {
        nodes
            .iter()
            .copied()
            .map(|n| {
                let prefix = self.node_comment_prefix(parser, n);
                let suffix = self.node_comment_suffix(parser, n);
                let code = self.generate_statement(parser, ctx, n);
                format!("{}{}{}", prefix, code, suffix)
            })
            .collect()
    }

    fn generate_statement(&mut self, parser: &Parser, ctx: &SemCtx, node: NodeId) -> String {
        if node.is_error_or_empty() {
            return String::new();
        }

        match parser.get_node(node).unwrap() {
            /* SimpleStatement */
            AstNode::NullStatement | AstNode::Null => String::new(),
            AstNode::AssignmentStatement { name, expression } => {
                // 变体字段赋值 → S.set_field(val)
                if let AstNode::SelectedComponent { prefix, selector_name } = parser.get_node(*name).unwrap() {
                    let prefix_val = self.generate_name(parser, ctx, *prefix);
                    let field = Self::node_text(parser, *selector_name);
                    if self.is_variant_field(ctx, &prefix_val.to_string(), &field) {
                        let mapped_field = self.map_var_name(&field);
                        let setter =
                            proc_macro2::Ident::new(&format!("set_{}", mapped_field), proc_macro2::Span::call_site());
                        let mut val = self.generate_expression(parser, ctx, *expression);
                        if Self::is_literal(parser, *expression) {
                            val = quote! { (#val).into() };
                        }
                        return quote! { #prefix_val.#setter(#val); }.to_string();
                    }
                }
                let id = self.generate_name(parser, ctx, *name);
                let id_str = id.to_string();
                let mut val = self.generate_expression(parser, ctx, *expression);
                // literal → .into()；简单标识符 → ::from()；函数调用 → 不包装；复杂表达式 → .cast()
                if Self::is_literal(parser, *expression) {
                    val = quote! { (#val).into() };
                } else if Self::is_simple_name(parser, *expression) {
                    val = self.wrap_literal_for_var(ctx, &id_str, val);
                } else if Self::is_func_call(parser, ctx, *expression) {
                    // 函数调用已有返回类型，不需要包装
                } else {
                    val = self.wrap_assign_with_cast(ctx, &id_str, val);
                }
                quote! { #id = #val; }.to_string()
            }
            AstNode::ExitStatement { name, condition } => {
                let label = self.generate_name(parser, ctx, *name);
                let cond = self.generate_expression(parser, ctx, *condition);

                match (label.is_empty(), condition.is_empty()) {
                    (true, true) => quote! { break; }.to_string(),
                    (true, false) => quote! {
                        if #cond {
                            break;
                        }
                    }
                    .to_string(),
                    (false, true) => format!("break '{}", label),
                    (false, false) => format!("if {} {{ break '{}; }} ", cond, label),
                }
            }
            AstNode::GotoStatement { .. } => quote! { unimplemented!("goto statement") }.to_string(),
            AstNode::ProcedureCallStatement {
                name,
                parameter_associations,
            } => {
                let proc_name = self.generate_name(parser, ctx, *name);
                let proc_name_str = proc_name.to_string();

                // Get(X) → 从 stdin 读取
                if proc_name_str == "Get" {
                    return self.generate_get(parser, ctx, parameter_associations).to_string();
                }

                let is_user_fn = !matches!(proc_name_str.as_str(), "Put" | "Put_Line" | "Get");
                let params: Vec<_> = parameter_associations
                    .iter()
                    .map(|n| {
                        let (arg_node, _) = match parser.get_node(*n).unwrap() {
                            AstNode::ParameterAssociation {
                                explicit_actual_parameter,
                                ..
                            } => (*explicit_actual_parameter, true),
                            _ => (*n, false),
                        };
                        let arg = self.generate_expression(parser, ctx, arg_node);
                        if is_user_fn && Self::is_literal(parser, arg_node) {
                            quote! { (#arg).into() }
                        } else if is_user_fn {
                            quote! { (#arg).cast() }
                        } else {
                            arg
                        }
                    })
                    .collect();

                // Put/Put_Line: 避免 println!(format!(...)) 嵌套，表达式用 "{}", *#p
                if proc_name_str == "Put" || proc_name_str == "Put_Line" {
                    let mut fmt_parts: Vec<TokenStream> = Vec::new();
                    let mut args: Vec<TokenStream> = Vec::new();
                    for (i, p) in params.iter().enumerate() {
                        let s = p.to_string();
                        if s.starts_with('"') {
                            fmt_parts.push(p.clone());
                        } else {
                            // 查原始 AST 参数类型，非原语类型需要 deref 打印
                            let arg = if let Some(var_name) = Self::param_var_name(parser, parameter_associations, i) {
                                if self.needs_deref_for_print(ctx, &var_name) {
                                    let vi = proc_macro2::Ident::new(&var_name, proc_macro2::Span::call_site());
                                    quote! { *#vi }
                                } else {
                                    p.clone()
                                }
                            } else {
                                p.clone()
                            };
                            fmt_parts.push(quote! { "{}" });
                            args.push(arg);
                        }
                    }
                    let fmt_str = if fmt_parts.len() == 1 {
                        fmt_parts[0].clone()
                    } else {
                        quote! { "{}" }
                    };
                    let macro_name = if proc_name_str == "Put" { "print" } else { "println" };
                    let mi = proc_macro2::Ident::new(macro_name, proc_macro2::Span::call_site());
                    if args.is_empty() {
                        return quote! { #mi ! (#fmt_str); }.to_string();
                    }
                    return quote! { #mi ! (#fmt_str, #(#args),*); }.to_string();
                }

                Self::ada_fn_to_rust(proc_name, params).to_string()
            }
            AstNode::ReturnStatement { expression } => {
                if expression.is_empty() {
                    quote! { return; }.to_string()
                } else {
                    let val = self.generate_expression(parser, ctx, *expression);
                    let val = self.wrap_return_value(ctx, val);
                    quote! { return #val; }.to_string()
                }
            }
            AstNode::RaiseStatement { name } => {
                let exc_name = Self::node_text(parser, *name);
                quote! { std::panic::panic_any(#exc_name); }.to_string()
            }
            AstNode::EntryCallStatement
            | AstNode::RequeueStatement { .. }
            | AstNode::DelayRelativeStatement { .. }
            | AstNode::DelayUntilStatement { .. }
            | AstNode::AbortStatement { .. }
            | AstNode::CodeStatement { .. } => quote! { unimplemented!("advanced Ada feature") }.to_string(),
            /* CompoundStatement */
            AstNode::IfStatement {
                condition,
                then_statements,
                elsif_parts,
                else_statements,
            } => {
                let if_cond = self.generate_expression(parser, ctx, *condition);
                let if_body = self.generate_statements(parser, ctx, then_statements).join(" ");
                let else_if_str: String = elsif_parts
                    .iter()
                    .copied()
                    .map(|n| {
                        if let AstNode::ElsifPart {
                            condition,
                            then_statements,
                        } = parser.get_node(n).unwrap()
                        {
                            let c = self.generate_expression(parser, ctx, *condition);
                            let b = self.generate_statements(parser, ctx, then_statements).join(" ");
                            format!(" else if {} {{ {} }}", c, b)
                        } else {
                            unreachable!()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("");
                if !else_statements.is_empty() {
                    let else_body = self.generate_statements(parser, ctx, else_statements).join(" ");
                    let trail = self.node_trailing_block(parser, node);
                    format!(
                        "if {} {{ {} }}{} else {{ {} }}{}",
                        if_cond, if_body, else_if_str, else_body, trail
                    )
                } else {
                    let trail = self.node_trailing_block(parser, node);
                    format!("if {} {{ {} }}{}{}", if_cond, if_body, else_if_str, trail)
                }
            }
            AstNode::CaseStatement {
                expression,
                alternatives,
            } => {
                let val = self.generate_expression(parser, ctx, *expression);
                let val_type = self.resolve_var_type(parser, ctx, *expression);
                // 提前计算是否需要 deref，避免与下方 map 闭包的 borrow 冲突
                let needs_deref = val_type.as_ref().is_some_and(|ty| {
                    self.lookup_descriptor(ctx, ty).is_some_and(|d| {
                        !matches!(
                            d,
                            TypeDescriptor::Primitive { .. }
                                | TypeDescriptor::Enumeration {
                                    is_predefined: true,
                                    ..
                                }
                        )
                    })
                });

                // 检查是否有 others 分支
                let has_others = alternatives.iter().any(|&n| {
                    if let AstNode::CaseStatementAlternative { discrete_choices, .. } = parser.get_node(n).unwrap() {
                        discrete_choices
                            .iter()
                            .any(|&c| matches!(parser.get_node(c).unwrap(), AstNode::OthersChoice))
                    } else {
                        false
                    }
                });

                let case_strs: Vec<String> = alternatives
                    .iter()
                    .copied()
                    .map(|n| {
                        if let AstNode::CaseStatementAlternative {
                            discrete_choices,
                            statements,
                        } = parser.get_node(n).unwrap()
                        {
                            let choices: Vec<String> = discrete_choices
                                .iter()
                                .copied()
                                .map(|n| match parser.get_node(n).unwrap() {
                                    AstNode::OthersChoice => "_".to_string(),
                                    AstNode::Range { low_bound, high_bound } => {
                                        let low = self.generate_expression(parser, ctx, *low_bound).to_string();
                                        let high = self.generate_expression(parser, ctx, *high_bound).to_string();
                                        if needs_deref {
                                            format!("{}..={}", low, high)
                                        } else {
                                            format!("__val if ({}..={}).contains(&__val)", low, high)
                                        }
                                    }
                                    AstNode::AttributeReference { .. } => todo!(),
                                    AstNode::SubtypeIndication { .. } => todo!(),
                                    _ => self.generate_expression(parser, ctx, n).to_string(),
                                })
                                .collect();
                            let body = self.generate_statements(parser, ctx, statements).join(" ");
                            // 单条简单语句不用大括号包裹，用逗号结尾更简洁
                            if statements.len() == 1 && Self::is_simple_statement(parser, statements[0]) {
                                let single = body.trim_end_matches(';').trim_end();
                                format!("{} => {},", choices.join(" | "), single)
                            } else {
                                format!("{} => {{ {} }}", choices.join(" | "), body)
                            }
                        } else {
                            unreachable!()
                        }
                    })
                    .collect();
                let default_arm = if !has_others {
                    "_ => {}".to_string()
                } else {
                    String::new()
                };
                let match_val = if needs_deref {
                    format!("*{}", val.to_string())
                } else {
                    val.to_string()
                };
                let arms = if default_arm.is_empty() {
                    case_strs.join(" ")
                } else {
                    format!("{} {}", case_strs.join(" "), default_arm)
                };
                let trail = self.node_trailing_block(parser, node);
                format!("match {} {{ {} }}{}", match_val, arms, trail)
            }
            AstNode::LoopStatement {
                identifier,
                iteration_scheme,
                statements,
                ..
            } => {
                let id = self.generate_name(parser, ctx, *identifier);
                // 仅当循环体内有 exit/break 引用此标签时才输出
                let label_used = id.is_empty() || Self::label_is_referenced(parser, statements, *identifier);

                let iteration = if iteration_scheme.is_empty() {
                    "loop".to_string()
                } else if let AstNode::IterationScheme {
                    condition,
                    loop_parameter_specification,
                } = parser.get_node(*iteration_scheme).unwrap()
                {
                    if condition.is_empty() {
                        if let AstNode::LoopParameterSpecification {
                            defining_identifier,
                            discrete_subtype_definition,
                            reverse_present,
                        } = parser.get_node(*loop_parameter_specification).unwrap()
                        {
                            let id = self.generate_name(parser, ctx, *defining_identifier);
                            match parser.get_node(*discrete_subtype_definition).unwrap() {
                                AstNode::Range { low_bound, high_bound } => {
                                    let low = self.generate_expression(parser, ctx, *low_bound);
                                    let high = self.generate_expression(parser, ctx, *high_bound);
                                    if *reverse_present {
                                        format!("for {} in ({}..={}).rev()", id, low, high)
                                    } else {
                                        format!("for {} in {}..={}", id, low, high)
                                    }
                                }
                                AstNode::AttributeReference { .. } => todo!(),
                                AstNode::SubtypeIndication { .. } => todo!(),
                                _ => {
                                    let name = Self::node_text(parser, *discrete_subtype_definition);
                                    let desc = self.lookup_descriptor(ctx, &name);
                                    // 枚举迭代 or 整数/浮点子类型迭代
                                    let repr = desc.and_then(|d| match d {
                                        TypeDescriptor::Enumeration { repr, .. } => Some(*repr),
                                        TypeDescriptor::SignedInteger { inner, .. }
                                        | TypeDescriptor::FloatingPoint { inner, .. }
                                        | TypeDescriptor::Modular { inner, .. } => Some(inner),
                                        _ => None,
                                    });
                                    if let (true, Some(repr)) = (!name.is_empty(), repr) {
                                        let ti = proc_macro2::Ident::new(&name, proc_macro2::Span::call_site());
                                        let ri = proc_macro2::Ident::new(repr, proc_macro2::Span::call_site());
                                        let range = if *reverse_present {
                                            format!(
                                                "(<{} as ada_runtime::Scalar>::first() as {} ..= <{} as ada_runtime::Scalar>::last() as {}).rev()",
                                                ti, ri, ti, ri
                                            )
                                        } else {
                                            format!(
                                                "<{} as ada_runtime::Scalar>::first() as {} ..= <{} as ada_runtime::Scalar>::last() as {}",
                                                ti, ri, ti, ri
                                            )
                                        };
                                        let body_str = self.generate_statements(parser, ctx, statements).join(" ");
                                        return if label_used {
                                            format!("'{}: for {} in {} {{ {} }}", id, id, range, body_str)
                                        } else {
                                            format!("for {} in {} {{ {} }}", id, range, body_str)
                                        };
                                    } else {
                                        format!("for {} in 0..0 /* TODO: unsupported range */", id)
                                    }
                                }
                            }
                        } else {
                            unreachable!()
                        }
                    } else {
                        let cond = self.generate_expression(parser, ctx, *condition).to_string();
                        format!("while {}", cond)
                    }
                } else {
                    unreachable!()
                };

                let body = self.generate_statements(parser, ctx, statements).join(" ");
                let trail = self.node_trailing_block(parser, node);

                if label_used {
                    format!("'{}: {} {{ {} }}{}", id, iteration, body, trail)
                } else {
                    format!("{} {{ {} }}{}", iteration, body, trail)
                }
            }
            AstNode::BlockStatement {
                declarations,
                handled_statement_sequence,
                ..
            } => {
                let decl: Vec<_> = declarations
                    .iter()
                    .map(|d| self.generate_declaration(parser, ctx, *d))
                    .collect();
                let body = self.generate_handled_statements(parser, ctx, *handled_statement_sequence);
                let decl_str: String = decl.iter().map(|d| d.to_string()).collect::<Vec<_>>().join("\n");
                format!("{{\n{}\n{}\n}}", decl_str, body)
            }
            _ => String::new(), // 暂不支持的语句类型，跳过
        }
    }

    /// 检查 label_node（循环标签）是否被语句列表中的 exit/break 引用
    fn label_is_referenced(parser: &Parser, statements: &[NodeId], label_node: NodeId) -> bool {
        let label_text = Self::node_text(parser, label_node);
        if label_text.is_empty() {
            return false;
        }
        Self::scan_label_usage(parser, statements, &label_text)
    }

    fn scan_label_usage(parser: &Parser, statements: &[NodeId], label_text: &str) -> bool {
        for &stmt in statements {
            if Self::stmt_uses_label(parser, stmt, label_text) {
                return true;
            }
        }
        false
    }

    fn stmt_uses_label(parser: &Parser, node: NodeId, label_text: &str) -> bool {
        if node.is_error_or_empty() {
            return false;
        }
        match parser.get_node(node).unwrap() {
            AstNode::ExitStatement { name, .. } => {
                !name.is_empty() && Self::node_text(parser, *name).eq_ignore_ascii_case(label_text)
            }
            AstNode::IfStatement {
                then_statements,
                elsif_parts,
                else_statements,
                ..
            } => {
                Self::scan_label_usage(parser, then_statements, label_text)
                    || Self::scan_label_usage(parser, else_statements, label_text)
                    || elsif_parts.iter().any(|&elsif| {
                        if let AstNode::ElsifPart { then_statements, .. } = parser.get_node(elsif).unwrap() {
                            Self::scan_label_usage(parser, then_statements, label_text)
                        } else {
                            false
                        }
                    })
            }
            AstNode::LoopStatement { statements, .. } => {
                Self::scan_label_usage(parser, statements, label_text)
            }
            AstNode::CaseStatement { alternatives, .. } => alternatives.iter().any(|&alt| {
                if let AstNode::CaseStatementAlternative { statements, .. } = parser.get_node(alt).unwrap() {
                    Self::scan_label_usage(parser, statements, label_text)
                } else {
                    false
                }
            }),
            AstNode::BlockStatement { handled_statement_sequence, .. } => {
                if let AstNode::HandledSequenceOfStatements { statements, .. } =
                    parser.get_node(*handled_statement_sequence).unwrap()
                {
                    Self::scan_label_usage(parser, statements, label_text)
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    // ── 表达式 ────────────────────────────────────

    fn generate_expression(&mut self, parser: &Parser, ctx: &SemCtx, node: NodeId) -> TokenStream {
        if node.is_error_or_empty() {
            return quote! {};
        }

        match parser.get_node(node).unwrap() {
            /* BinaryOps */
            AstNode::OpExpon { left_opnd, right_opnd }
            | AstNode::OpAnd { left_opnd, right_opnd }
            | AstNode::OpOr { left_opnd, right_opnd }
            | AstNode::OpXor { left_opnd, right_opnd }
            | AstNode::AndThen { left_opnd, right_opnd }
            | AstNode::OrElse { left_opnd, right_opnd }
            | AstNode::OpLt { left_opnd, right_opnd }
            | AstNode::OpEq { left_opnd, right_opnd }
            | AstNode::OpGt { left_opnd, right_opnd }
            | AstNode::OpNe { left_opnd, right_opnd }
            | AstNode::OpGe { left_opnd, right_opnd }
            | AstNode::OpLe { left_opnd, right_opnd }
            | AstNode::In { left_opnd, right_opnd }
            | AstNode::NotIn { left_opnd, right_opnd }
            | AstNode::OpMultiply { left_opnd, right_opnd }
            | AstNode::OpMod { left_opnd, right_opnd }
            | AstNode::OpRem { left_opnd, right_opnd }
            | AstNode::OpDivide { left_opnd, right_opnd }
            | AstNode::OpConcat { left_opnd, right_opnd }
            | AstNode::OpSubtract { left_opnd, right_opnd }
            | AstNode::OpAdd { left_opnd, right_opnd } => {
                let op_kind = parser.get_node(node).unwrap().kind();
                self.generate_binary_op(parser, ctx, *left_opnd, *right_opnd, node, op_kind)
            }
            /* UnaryOps */
            AstNode::OpMinus { right_opnd }
            | AstNode::OpPlus { right_opnd }
            | AstNode::OpAbs { right_opnd }
            | AstNode::OpNot { right_opnd } => {
                let op_kind = parser.get_node(node).unwrap().kind();
                self.generate_unary_op(parser, ctx, *right_opnd, op_kind)
            }
            /* Literals */
            AstNode::IntegerLiteral(num) | AstNode::RealLiteral(num) => {
                let op_kind = parser.get_node(node).unwrap().kind();
                Self::generate_numeric_literal(num, op_kind)
            }
            AstNode::StringLiteral(s) => quote! { #s },
            /* Null */
            AstNode::Null => quote! { todo!("暂时不支持指针") },
            /* Name */
            AstNode::Identifier(_)
            | AstNode::OperatorSymbol(_)
            | AstNode::CharacterLiteral(_)
            | AstNode::SelectedComponent { .. }
            | AstNode::AttributeReference { .. }
            | AstNode::Slice { .. }
            | AstNode::IndexedComponent { .. }
            | AstNode::FunctionCall { .. } => self.generate_name(parser, ctx, node),
            /* QualifiedExpression */
            /* Aggregate: (1, 2, 3) → vec![...] */
            AstNode::Aggregate { expressions, .. } => {
                let items: Vec<_> = expressions
                    .iter()
                    .map(|&e| {
                        let expr = self.generate_expression(parser, ctx, e);
                        // Integer literal 在 aggregate 中需要用 ::from() 包装
                        if Self::is_literal(parser, e) {
                            quote! { Integer::from(#expr) }
                        } else {
                            expr
                        }
                    })
                    .collect();
                quote! { vec![#(#items),*] }
            }
            /* Ada 1..10 → Rust 1..=10 */
            AstNode::Range { low_bound, high_bound } => {
                let low = self.generate_expression(parser, ctx, *low_bound);
                let high = self.generate_expression(parser, ctx, *high_bound);
                quote! { (#low..=#high) }
            }
            AstNode::QualifiedExpression { .. } | AstNode::Allocator { .. } | _ => quote! { todo!() },
        }
    }

    fn generate_binary_op(
        &mut self,
        parser: &Parser,
        ctx: &SemCtx,
        left: NodeId,
        right: NodeId,
        node: NodeId,
        op: AstNodeKind,
    ) -> TokenStream {
        if left.is_error_or_empty() || right.is_error_or_empty() {
            return quote! {};
        }

        let mut lhs = self.generate_expression(parser, ctx, left);
        let mut rhs = self.generate_expression(parser, ctx, right);
        let raw_rhs = rhs.clone(); // save before literal wrapping

        // 检查操作数类型：如果一边是 literal，另一边是非原语类型变量，提升 literal
        let left_type = self.resolve_var_type(parser, ctx, left);
        let right_type = self.resolve_var_type(parser, ctx, right);
        let left_is_lit = Self::is_literal(parser, left);
        let right_is_lit = Self::is_literal(parser, right);

        if left_is_lit && right_type.is_some() {
            lhs = self.wrap_literal(ctx, right_type.as_ref().unwrap(), lhs);
        } else if right_is_lit && left_type.is_some() {
            rhs = self.wrap_literal(ctx, left_type.as_ref().unwrap(), rhs);
        }

        match op {
            AstNodeKind::OpExpon => {
                // Exponent must be Natural, not the LHS type
                let exp = if right_type.as_ref().is_some() {
                    quote! { (#raw_rhs).cast::<ada_runtime::standard::Natural>() }
                } else {
                    quote! { ada_runtime::standard::Natural::from(#raw_rhs) }
                };
                quote! { #lhs.pow(#exp) }
            }
            AstNodeKind::OpAnd => quote! { (#lhs) & (#rhs) },
            AstNodeKind::OpOr => quote! { (#lhs) | (#rhs) },
            AstNodeKind::OpXor => quote! { #lhs ^ #rhs },
            AstNodeKind::AndThen => quote! { #lhs && #rhs },
            AstNodeKind::OrElse => quote! { #lhs || #rhs },
            AstNodeKind::OpLt => quote! { #lhs < #rhs },
            AstNodeKind::OpEq => quote! { #lhs == #rhs },
            AstNodeKind::OpGt => quote! { #lhs > #rhs },
            AstNodeKind::OpNe => quote! { #lhs != #rhs },
            AstNodeKind::OpGe => quote! { #lhs >= #rhs },
            AstNodeKind::OpLe => quote! { #lhs <= #rhs },
            AstNodeKind::In => quote! { (#rhs).contains(&*#lhs) },
            AstNodeKind::NotIn => quote! { !(#rhs).contains(&*#lhs) },
            AstNodeKind::OpMultiply => quote! { #lhs * #rhs },
            AstNodeKind::OpMod => {
                // 仅当两侧都是 Ada 子类型时用 ada_mod，否则用内联模运算保持在 Rust 内建类型域
                if left_type.is_some() && right_type.is_some() {
                    let ty = left_type.as_ref().unwrap();
                    let base_ty = format!("{ty}Base");
                    let base_ident = proc_macro2::Ident::new(&base_ty, proc_macro2::Span::call_site());
                    quote! { (#lhs).cast::<#base_ident>().ada_mod(#rhs) }
                } else {
                    quote! { (((#lhs) % (#rhs)) + (#rhs)) % (#rhs) }
                }
            }
            AstNodeKind::OpRem => quote! { #lhs % #rhs },
            AstNodeKind::OpDivide => quote! { #lhs / #rhs },
            AstNodeKind::OpConcat => {
                let parts = Self::flatten_concat(parser, node);
                let fmt_str = "{}".repeat(parts.len());
                let part_tokens: Vec<_> = parts
                    .iter()
                    .map(|n| self.generate_expression(parser, ctx, *n))
                    .collect();
                quote! { format!(#fmt_str, #(#part_tokens),*) }
            }
            AstNodeKind::OpSubtract => quote! { #lhs - #rhs },
            AstNodeKind::OpAdd => quote! { #lhs + #rhs },
            _ => quote! { todo!("Unsupported binary operator") },
        }
    }

    fn generate_unary_op(&mut self, parser: &Parser, ctx: &SemCtx, right: NodeId, op: AstNodeKind) -> TokenStream {
        if right.is_error_or_empty() {
            return quote! {};
        }

        let rhs = self.generate_expression(parser, ctx, right);

        match op {
            AstNodeKind::OpMinus => quote! { -#rhs },
            AstNodeKind::OpPlus => quote! { #rhs },
            AstNodeKind::OpAbs => quote! { (#rhs).abs() },
            AstNodeKind::OpNot => quote! { !#rhs },
            _ => quote! { todo!("Unsupported unary operator") },
        }
    }

    fn generate_type(&mut self, parser: &Parser, ctx: &SemCtx, node: NodeId) -> TokenStream {
        if node.is_error_or_empty() {
            return quote! {};
        }

        match parser.get_node(node).unwrap() {
            AstNode::Identifier(name) | AstNode::DefiningIdentifier(name) => {
                let rust_name = match ctx.descriptor_of(name) {
                    Some(TypeDescriptor::Primitive { rust_type }) => rust_type.to_string(),
                    Some(_) if ctx.is_predefined_type(name) => name.clone(),
                    Some(_) => self.map_type_name(name),
                    _ => name.clone(),
                };
                let ident = proc_macro2::Ident::new(&rust_name, proc_macro2::Span::call_site());
                quote! { #ident }
            }
            AstNode::SubtypeIndication { subtype_mark, .. } => {
                return self.generate_type(parser, ctx, *subtype_mark);
            }
            AstNode::ComponentDefinition { subtype_indication, .. } => {
                return self.generate_type(parser, ctx, *subtype_indication);
            }
            AstNode::SelectedComponent { .. } | AstNode::AttributeReference { .. } | _ => {
                // 回退：用节点文本作为标识符
                let name = Self::node_text(parser, node);
                if name.is_empty() {
                    quote! { todo!("unsupported type node") }
                } else {
                    let ident = proc_macro2::Ident::new(&name, proc_macro2::Span::call_site());
                    quote! { #ident }
                }
            }
        }
    }

    fn generate_name(&mut self, parser: &Parser, ctx: &SemCtx, node: NodeId) -> TokenStream {
        if node.is_error_or_empty() {
            return quote! {};
        }

        match parser.get_node(node).unwrap() {
            AstNode::Identifier(name) | AstNode::DefiningIdentifier(name) => {
                // Boolean 字面量映射
                match name.as_str() {
                    "True" => return quote! { true },
                    "False" => return quote! { false },
                    _ => {}
                }
                // 枚举字面量 → TypeName::Variant
                if let Some(enum_type) = Self::resolve_enum_type(ctx, name) {
                    let mapped_inner = self.map_type_name(&enum_type);
                    let type_ident = proc_macro2::Ident::new(&mapped_inner, proc_macro2::Span::call_site());
                    let var_ident = proc_macro2::Ident::new(name, proc_macro2::Span::call_site());
                    return quote! { #type_ident::#var_ident };
                }
                // 标准库名不映射; 用户自定义类型 → PascalCase; 变量/函数 → snake_case
                let mapped = if Self::is_builtin_name(name) {
                    name.to_string()
                } else if ctx.is_predefined_type(name) {
                    name.to_string()
                } else if ctx.descriptor_of(name).is_some() {
                    self.map_type_name(name)
                } else {
                    self.map_var_name(name)
                };
                let ident = proc_macro2::Ident::new(&mapped, proc_macro2::Span::call_site());
                quote! { #ident }
            }
            AstNode::CharacterLiteral(c) => quote! { #c },
            AstNode::AttributeReference {
                prefix,
                attribute_name,
                expression,
            } => {
                let prefix_val = self.generate_name(parser, ctx, *prefix);
                match attribute_name {
                    lexer::names::AttributeKind::Image => {
                        let arg = if expression.is_error_or_empty() {
                            quote! { #prefix_val }
                        } else {
                            self.generate_expression(parser, ctx, *expression)
                        };
                        quote! { (#arg).to_string() }
                    }
                    lexer::names::AttributeKind::Last => {
                        let type_name = Self::node_text(parser, *prefix);
                        let ti = proc_macro2::Ident::new(&type_name, proc_macro2::Span::call_site());
                        // last() 返回 Base，用 .cast() 转为约束子类型
                        quote! { <#ti as ada_runtime::Scalar>::last().cast::<#ti>() }
                    }
                    lexer::names::AttributeKind::First => {
                        let type_name = Self::node_text(parser, *prefix);
                        let ti = proc_macro2::Ident::new(&type_name, proc_macro2::Span::call_site());
                        quote! { <#ti as ada_runtime::Scalar>::first().cast::<#ti>() }
                    }
                    _ => quote! { todo!("unsupported attribute") },
                }
            }
            AstNode::SelectedComponent { prefix, selector_name } => {
                let prefix_val = self.generate_name(parser, ctx, *prefix);
                let field = Self::node_text(parser, *selector_name);
                if self.is_variant_field(ctx, &prefix_val.to_string(), &field) {
                    let mapped_field = self.map_var_name(&field);
                    let getter =
                        proc_macro2::Ident::new(&format!("get_{}", mapped_field), proc_macro2::Span::call_site());
                    return quote! { #prefix_val.#getter().unwrap() };
                }
                let mapped_fi = proc_macro2::Ident::new(&self.map_var_name(&field), proc_macro2::Span::call_site());
                quote! { #prefix_val.#mapped_fi }
            }
            AstNode::OperatorSymbol(_) | AstNode::Slice { .. } => {
                quote! { todo!("不支持节点") }
            }
            AstNode::IndexedComponent {
                prefix: name,
                expressions: vals,
            } => {
                let prefix_name = Self::node_text(parser, *name);
                // 函数调用 Func(X) → 语义判定：符号表中已注册为 Function
                if ctx
                    .symbols
                    .lookup_symbol(&prefix_name)
                    .is_some_and(|e| matches!(e, SymbolEntry::Function { .. }))
                {
                    let fn_name = self.generate_name(parser, ctx, *name);
                    let params: Vec<_> = vals.iter().map(|&n| self.generate_expression(parser, ctx, n)).collect();
                    return quote! { #fn_name(#(#params),*) };
                }
                // TypeName(expr) → 类型转换而非数组下标
                if self.lookup_descriptor(ctx, &prefix_name).is_some()
                    && !self.variable_types.contains_key(&prefix_name)
                {
                    let inner_val = vals
                        .first()
                        .map(|&n| self.generate_expression(parser, ctx, n))
                        .unwrap_or(quote! { todo!() });
                    return inner_val;
                }
                let arr_name = self.generate_name(parser, ctx, *name);
                let indices: Vec<_> = vals
                    .iter()
                    .map(|&n| {
                        let expr = self.generate_expression(parser, ctx, n);
                        quote! { [(#expr - 1) as usize] }
                    })
                    .collect();
                quote! { #arr_name #(#indices)* }
            }
            AstNode::FunctionCall {
                name,
                parameter_associations: vals,
            } => {
                let fn_name = self.generate_name(parser, ctx, *name);
                let params: Vec<_> = vals
                    .iter()
                    .map(|n| {
                        let (arg_node, _) = match parser.get_node(*n).unwrap() {
                            AstNode::ParameterAssociation {
                                explicit_actual_parameter,
                                ..
                            } => (*explicit_actual_parameter, true),
                            _ => (*n, false),
                        };
                        let mut arg = self.generate_expression(parser, ctx, arg_node);
                        // literal 实参 → ::from() 包装
                        if Self::is_literal(parser, arg_node) {
                            // 尝试用 Integer::from 包装（常见情况）
                            arg = quote! { Integer::from(#arg) };
                        }
                        arg
                    })
                    .collect();

                quote! { #fn_name(#(#params),*) }
            }
            _ => quote! { todo!("不支持节点") },
        }
    }

    fn generate_numeric_literal(lit: &str, op: AstNodeKind) -> TokenStream {
        if lit.is_empty() {
            return quote! {};
        }

        if !lit.contains('#') {
            return lit.parse::<TokenStream>().unwrap_or_else(|_| quote! { todo!() });
        }

        match op {
            AstNodeKind::IntegerLiteral => {
                let hash_pos = lit.find('#').unwrap();
                let (base_str, num_str) = (&lit[0..hash_pos], &lit[hash_pos + 1..lit.len() - 1]);
                let base = u32::from_str_radix(base_str, 10).unwrap();
                let result = match base {
                    2 => format!("0b{}", num_str),
                    8 => format!("0o{}", num_str),
                    10 => format!("{}", num_str),
                    16 => format!("0x{}", num_str),
                    _ => return quote! { todo!("不支持的进制") },
                };
                result.parse::<TokenStream>().unwrap_or_else(|_| quote! { todo!() })
            }
            AstNodeKind::RealLiteral => {
                let hash1_pos = lit.find('#').unwrap();
                let hash2_pos = lit[hash1_pos + 1..].find('#').unwrap();
                let (base_str, num_str) = (&lit[0..hash1_pos], &lit[hash1_pos + 1..hash2_pos]);
                let base = u32::from_str_radix(base_str, 10).unwrap();
                if base != 10 {
                    return quote! { todo!("不支持十进制以外的进制作为浮点数") };
                }
                let result = if hash2_pos == lit.len() {
                    num_str.to_string()
                } else {
                    format!("{}E{}", num_str, &lit[hash2_pos + 1..])
                };
                result.parse::<TokenStream>().unwrap_or_else(|_| quote! { todo!() })
            }
            _ => quote! { todo!() },
        }
    }

    // ── 宏调用格式化 ──────────────────────────────

    fn format_macro_call(macro_name: &str, params: Vec<(&str, String)>) -> TokenStream {
        let mut s = format!("{} ! {{\n", macro_name);
        for (k, v) in &params {
            s.push_str(&format!("    {} = {},\n", k, v));
        }
        s.push('}');
        s.parse().unwrap_or_else(|_| quote! {})
    }

    // ── 工具 ──────────────────────────────────────

    /// 从任意 AST 节点提取文本表示（回退用）
    /// 检查字段是否为变体字段（记录有判别式且字段不在固定组件中）
    fn is_variant_field(&self, ctx: &SemCtx, var_name: &str, field_name: &str) -> bool {
        let type_name = match self.variable_types.get(var_name) {
            Some(t) => t,
            None => return false,
        };
        match self.lookup_descriptor(ctx, type_name) {
            Some(TypeDescriptor::Record {
                components,
                discriminants,
                ..
            }) => !discriminants.is_empty() && !components.iter().any(|(n, _)| n == field_name),
            _ => false,
        }
    }

    /// 展平 OpConcat 链：递归收集所有非拼接叶子节点
    fn flatten_concat(parser: &Parser, node: NodeId) -> Vec<NodeId> {
        match parser.get_node(node).unwrap() {
            AstNode::OpConcat { left_opnd, right_opnd } => {
                let mut parts = Self::flatten_concat(parser, *left_opnd);
                parts.extend(Self::flatten_concat(parser, *right_opnd));
                parts
            }
            _ => vec![node],
        }
    }

    fn is_builtin_name(name: &str) -> bool {
        matches!(
            name,
            "Put"
                | "Put_Line"
                | "Get"
                | "Get_Line"
                | "New_Line"
                | "Integer"
                | "Float"
                | "Boolean"
                | "String"
                | "Character"
                | "Natural"
                | "Positive"
                | "Wide_String"
                | "Wide_Character"
                | "True"
                | "False"
        )
    }

    fn node_text(parser: &Parser, node: NodeId) -> String {
        match parser.get_node(node).unwrap() {
            AstNode::Identifier(name) | AstNode::DefiningIdentifier(name) => name.clone(),
            other => other.kind().to_string(),
        }
    }

    /// 如果标识符是枚举字面量，返回所属枚举类型名
    fn resolve_enum_type(ctx: &SemCtx, name: &str) -> Option<String> {
        match ctx.symbols.lookup_symbol(name) {
            Some(SymbolEntry::Function {
                return_type, params, ..
            }) if params.is_empty() => match ctx.symbols.get_entry(*return_type) {
                Some(SymbolEntry::Type {
                    name: type_name,
                    descriptor:
                        TypeDescriptor::Enumeration {
                            is_predefined: false, ..
                        },
                    ..
                }) => Some(format!("{type_name}Inner")),
                Some(SymbolEntry::Type {
                    name: type_name,
                    descriptor:
                        TypeDescriptor::Enumeration {
                            is_predefined: true, ..
                        },
                    ..
                }) => Some(type_name.clone()),
                _ => None,
            },
            _ => None,
        }
    }

    fn is_literal(parser: &Parser, node: NodeId) -> bool {
        match parser.get_node(node).unwrap() {
            AstNode::IntegerLiteral(_) | AstNode::RealLiteral(_) => true,
            AstNode::OpMinus { right_opnd } => Self::is_literal(parser, *right_opnd),
            AstNode::OpPlus { right_opnd } => Self::is_literal(parser, *right_opnd),
            _ => false,
        }
    }

    fn is_func_call(parser: &Parser, ctx: &SemCtx, node: NodeId) -> bool {
        if let AstNode::IndexedComponent { prefix, .. } = parser.get_node(node).unwrap() {
            let name = Self::node_text(parser, *prefix);
            ctx.symbols
                .lookup_symbol(&name)
                .is_some_and(|e| matches!(e, SymbolEntry::Function { .. }))
        } else {
            false
        }
    }

    fn is_simple_name(parser: &Parser, node: NodeId) -> bool {
        matches!(
            parser.get_node(node).unwrap().kind(),
            AstNodeKind::Identifier | AstNodeKind::DefiningIdentifier | AstNodeKind::CharacterLiteral
        )
    }

    /// 语句是否为简单语句（可在 match 分支中用 `,` 结尾，无需 `{}` 包裹）
    fn is_simple_statement(parser: &Parser, node: NodeId) -> bool {
        !matches!(
            parser.get_node(node).unwrap().kind(),
            AstNodeKind::IfStatement
                | AstNodeKind::LoopStatement
                | AstNodeKind::BlockStatement
                | AstNodeKind::CaseStatement
                | AstNodeKind::NullStatement
                | AstNodeKind::Null
        )
    }

    fn generate_id(parser: &Parser, node: NodeId) -> TokenStream {
        if node.is_error_or_empty() {
            return quote! {};
        }

        let node = parser.get_node(node).unwrap();
        match node.kind() {
            AstNodeKind::Identifier
            | AstNodeKind::OperatorSymbol
            | AstNodeKind::CharacterLiteral
            | AstNodeKind::DefiningIdentifier
            | AstNodeKind::DefiningOperatorSymbol
            | AstNodeKind::DefiningCharacterLiteral => {
                let name = node.get_chars();
                let ident = proc_macro2::Ident::new(&name, proc_macro2::Span::call_site());
                quote! { #ident }
            }
            _ => quote! { todo!() },
        }
    }

    fn ada_fn_to_rust(f: TokenStream, params: Vec<TokenStream>) -> TokenStream {
        let f_str: &str = &f.to_string();
        match f_str {
            "Put" => quote! { print!(#(#params),*); },
            "Put_Line" => quote! { println!(#(#params),*); },
            f => {
                // 检查是否为合法的 Rust 标识符，非法的用 unimplemented 回退
                if f.chars().all(|c| c.is_alphanumeric() || c == '_') && !f.starts_with(|c: char| c.is_ascii_digit()) {
                    let ident = proc_macro2::Ident::new(f, proc_macro2::Span::call_site());
                    quote! { #ident(#(#params),*); }
                } else {
                    let fallback = f.to_string();
                    quote! { unimplemented!("call: {}", #fallback) }
                }
            }
        }
    }

    pub fn generate_signed_integer(&mut self, name: &str) -> TokenStream {
        let trait_marco = if self.macros.contains("signed_integer") {
            quote! {}
        } else {
            self.macros.insert("signed_integer".to_string());
            quote! {
                macro_rules! impl_signed_integer {
                    ($type:ty, $inner_type: ty) => {
                        impl std::ops::Add for $type {
                            type Output = Self;
                            fn add(self, rhs: Self) -> Self {
                                self.0
                                    .checked_add(rhs.0)
                                    .ok_or_else(|| panic!("Constraint Error"))
                                    .and_then(|result| {
                                    })
                            }
                        }

                        impl std::ops::Add<i64> for $type {
                            type Output = Self;
                            fn add(self, rhs: i64) -> Self {
                                (self.0 as i64).saturating_add(rhs.0)
                            }
                        }

                    }
                }
            }
        };
        let ident = proc_macro2::Ident::new(name, proc_macro2::Span::call_site());
        quote! {
            #trait_marco
            trait #ident {

            }
        }
    }

    fn build_variant_part_str(
        &mut self,
        parser: &Parser,
        type_definition: NodeId,
        discr_types: &HashMap<String, String>,
    ) -> Option<String> {
        if let AstNode::RecordDefinition { component_list, .. } = parser.get_node(type_definition).unwrap() {
            let comp_list = parser.get_node(*component_list).unwrap();
            for c in comp_list.child_ids() {
                if let AstNode::VariantPart { name, variants } = parser.get_node(c).unwrap() {
                    let scrutinee_ada = Self::node_text(parser, *name);
                    let scrutinee_name = self.map_var_name(&scrutinee_ada);
                    let scrutinee_type = discr_types
                        .get(&scrutinee_ada)
                        .cloned()
                        .unwrap_or_else(|| "Integer".to_string());

                    // 按变体分组收集组件: pool[group_idx] = Vec<component>
                    let mut groups: Vec<Vec<TokenStream>> = Vec::new();
                    let mut variant_entries: Vec<TokenStream> = Vec::new();

                    for &v in variants.iter() {
                        if let AstNode::Variant {
                            discrete_choices,
                            component_list: vcomp_list,
                        } = parser.get_node(v).unwrap()
                        {
                            let mut group: Vec<TokenStream> = Vec::new();
                            self.collect_components(parser, *vcomp_list, &mut group);
                            let group_idx = groups.len();
                            groups.push(group);

                            for &dc in discrete_choices.iter() {
                                let choice_text = Self::node_text(parser, dc);
                                let ci = proc_macro2::Ident::new(&choice_text, proc_macro2::Span::call_site());
                                let ti = proc_macro2::Ident::new(&scrutinee_type, proc_macro2::Span::call_site());
                                let idx_lit = proc_macro2::Literal::usize_unsuffixed(group_idx);
                                variant_entries.push(quote! { [#ti :: #ci, #idx_lit] });
                            }
                        }
                    }

                    // scrutinees: [[name, type]]
                    let si = proc_macro2::Ident::new(&scrutinee_name, proc_macro2::Span::call_site());
                    let ti = proc_macro2::Ident::new(&scrutinee_type, proc_macro2::Span::call_site());

                    // component_pool: groups as [[...], [...]]
                    let groups_str = groups
                        .iter()
                        .map(|g| {
                            let items = g.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ");
                            format!("[{}]", items)
                        })
                        .collect::<Vec<_>>()
                        .join(", ");

                    let entries_str = variant_entries
                        .iter()
                        .map(|t| t.to_string())
                        .collect::<Vec<_>>()
                        .join(", ");

                    let vp_str = format!("[[[{}, {}]], [{}], [{}]]", si, ti, groups_str, entries_str);
                    return Some(vp_str);
                }
            }
        }
        None
    }

    fn collect_components(&mut self, parser: &Parser, comp_list: NodeId, pool: &mut Vec<TokenStream>) {
        if let Some(node) = parser.get_node(comp_list) {
            for c in node.child_ids() {
                if let AstNode::ComponentDeclaration {
                    defining_identifier, ..
                } = parser.get_node(c).unwrap()
                {
                    let fname = Self::node_text(parser, *defining_identifier);
                    let mapped = self.map_var_name(&fname);
                    let fi = proc_macro2::Ident::new(&mapped, proc_macro2::Span::call_site());
                    pool.push(quote! { [#fi, Integer] });
                }
            }
        }
    }

    fn extract_discriminant_types(parser: &Parser, full_type_decl: NodeId) -> HashMap<String, String> {
        let mut map = HashMap::new();
        if let AstNode::FullTypeDeclaration {
            discriminant_specifications,
            ..
        } = parser.get_node(full_type_decl).unwrap()
        {
            for &d in discriminant_specifications.iter() {
                if let AstNode::DiscriminantSpecification {
                    defining_identifier,
                    discriminant_type,
                    ..
                } = parser.get_node(d).unwrap()
                {
                    let name = Self::node_text(parser, *defining_identifier);
                    let ty = Self::node_text(parser, *discriminant_type);
                    map.insert(name, format!("{ty}Inner"));
                }
            }
        }
        map
    }

    fn extract_discriminant_init(parser: &Parser, obj_def: NodeId) -> Vec<(String, String)> {
        if let AstNode::SubtypeIndication { constraint, .. } = parser.get_node(obj_def).unwrap() {
            if let AstNode::IndexOrDiscriminantConstraint { constraints } = parser.get_node(*constraint).unwrap() {
                return constraints
                    .iter()
                    .filter_map(|&c| {
                        if let AstNode::DiscriminantAssociation {
                            selector_names,
                            expression,
                        } = parser.get_node(c).unwrap()
                        {
                            let discr_name = Self::node_text(parser, selector_names[0]);
                            let val_name = Self::node_text(parser, *expression);
                            Some((discr_name, val_name))
                        } else {
                            None
                        }
                    })
                    .collect();
            }
        }
        vec![]
    }

    fn param_var_name(parser: &Parser, param_nodes: &[NodeId], idx: usize) -> Option<String> {
        param_nodes.get(idx).and_then(|&n| {
            let node = match parser.get_node(n).unwrap() {
                AstNode::ParameterAssociation {
                    explicit_actual_parameter,
                    ..
                } => *explicit_actual_parameter,
                _ => n,
            };
            let s = Self::node_text(parser, node);
            if s.is_empty() { None } else { Some(s) }
        })
    }

    fn needs_deref_for_print(&self, ctx: &SemCtx, var_name: &str) -> bool {
        self.variable_types
            .get(var_name)
            .and_then(|ty| self.lookup_descriptor(ctx, ty))
            .is_some_and(|d| {
                !matches!(
                    d,
                    TypeDescriptor::Primitive { .. }
                        | TypeDescriptor::Enumeration {
                            is_predefined: true,
                            ..
                        }
                )
            })
    }

    // ── 类型桥接 ──────────────────────────────────

    /// 查找变量的类型名（通过 variable_types 追踪表）
    fn resolve_var_type(&self, parser: &Parser, ctx: &SemCtx, node: NodeId) -> Option<String> {
        match parser.get_node(node).unwrap() {
            AstNode::Identifier(name) | AstNode::DefiningIdentifier(name) => {
                // variable_types 存储的是映射后的名字，需要反过来查
                self.variable_types
                    .get(name)
                    .or_else(|| {
                        self.name_map
                            .get(name)
                            .and_then(|mapped| self.variable_types.get(mapped))
                    })
                    .cloned()
            }
            _ => None,
        }
    }

    fn wrap_literal(&self, ctx: &SemCtx, type_name: &str, lit: TokenStream) -> TokenStream {
        if let Some(desc) = self.lookup_descriptor(ctx, type_name) {
            if !matches!(
                desc,
                TypeDescriptor::Primitive { .. }
                    | TypeDescriptor::Enumeration {
                        is_predefined: true,
                        ..
                    }
            ) {
                let type_ident = proc_macro2::Ident::new(type_name, proc_macro2::Span::call_site());
                return quote! { #type_ident::from(#lit) };
            }
        }
        lit
    }

    /// 初始化变量时，非原语类型用 ::from() 构造
    /// 枚举类型和 Boolean 除外（字面量直接使用）
    fn wrap_init_with_from(&self, ctx: &SemCtx, type_name: &str, val: TokenStream) -> TokenStream {
        if let Some(desc) = self.lookup_descriptor(ctx, type_name) {
            match desc {
                TypeDescriptor::Primitive { .. }
                | TypeDescriptor::Enumeration {
                    is_predefined: true, ..
                } => {}
                TypeDescriptor::Array { .. } => {
                    let type_ident = proc_macro2::Ident::new(type_name, proc_macro2::Span::call_site());
                    let val_str = val.to_string();
                    if val_str.starts_with("format !") {
                        return quote! { #type_ident::from(&*#val) };
                    }
                    if val_str.starts_with('"') {
                        return quote! { #type_ident::from(#val) };
                    }
                    return quote! { #type_ident::new(#val) };
                }
                _ => {
                    // .cast() 已转好类型，不再包裹 ::from()
                    if val.to_string().contains("cast") {
                        return val;
                    }
                    let type_ident = proc_macro2::Ident::new(type_name, proc_macro2::Span::call_site());
                    return quote! { #type_ident::from(#val) };
                }
            }
        }
        val
    }

    /// 赋值时，非原语类型的目标变量需要用 .cast() 转换
    /// 生成 Get(X) → stdin 读取代码
    fn generate_get(&self, parser: &Parser, ctx: &SemCtx, params: &[NodeId]) -> TokenStream {
        let parts: Vec<_> = params
            .iter()
            .map(|&n| {
                let param_node = match parser.get_node(n).unwrap() {
                    AstNode::ParameterAssociation {
                        explicit_actual_parameter,
                        ..
                    } => *explicit_actual_parameter,
                    _ => n,
                };
                let var_name = Self::node_text(parser, param_node);
                let mapped_var = self.name_map.get(&var_name).cloned().unwrap_or(var_name.clone());
                let var_ident = proc_macro2::Ident::new(&mapped_var, proc_macro2::Span::call_site());
                let type_name = self
                    .variable_types
                    .get(&var_name)
                    .or_else(|| self.variable_types.get(&mapped_var))
                    .cloned();

                // Character → 直接读字符
                if type_name.as_deref() == Some("char") {
                    return quote! {
                        {
                            let mut __buf = std::string::String::new();
                            std::io::stdin().read_line(&mut __buf).unwrap();
                            #var_ident = __buf.chars().next().unwrap_or('\0');
                        }
                    };
                }

                // 其他非原语类型 → parse 后 ::from()
                if let Some(ref ty) = type_name {
                    if let Some(desc) = self.lookup_descriptor(ctx, ty) {
                        let parse_type = match desc {
                            TypeDescriptor::SignedInteger { inner, .. } | TypeDescriptor::Modular { inner, .. } => {
                                proc_macro2::Ident::new(inner, proc_macro2::Span::call_site())
                            }
                            TypeDescriptor::FloatingPoint { inner, .. } => {
                                proc_macro2::Ident::new(inner, proc_macro2::Span::call_site())
                            }
                            TypeDescriptor::Primitive { rust_type } => {
                                proc_macro2::Ident::new(rust_type, proc_macro2::Span::call_site())
                            }
                            _ => return quote! { unimplemented!("Get: unsupported type") },
                        };
                        let ty_ident = proc_macro2::Ident::new(ty, proc_macro2::Span::call_site());
                        return quote! {
                            {
                                let mut __buf = std::string::String::new();
                                std::io::stdin().read_line(&mut __buf).unwrap();
                                #var_ident = #ty_ident::from(
                                    __buf.trim().parse::<#parse_type>().unwrap()
                                );
                            }
                        };
                    }
                }

                quote! { unimplemented!("Get: unknown type") }
            })
            .collect();

        quote! { #(#parts)* }
    }

    fn wrap_return_value(&self, ctx: &SemCtx, val: TokenStream) -> TokenStream {
        if let Some(ref ty) = self.current_return_type {
            if let Some(desc) = self.lookup_descriptor(ctx, ty) {
                match desc {
                    TypeDescriptor::Primitive { .. }
                    | TypeDescriptor::Enumeration {
                        is_predefined: true, ..
                    }
                    | TypeDescriptor::Array { .. } => {}
                    _ => {
                        let type_ident = proc_macro2::Ident::new(ty, proc_macro2::Span::call_site());
                        return quote! { #type_ident::from(#val) };
                    }
                }
            }
        }
        val
    }

    fn wrap_literal_for_var(&self, ctx: &SemCtx, var_name: &str, val: TokenStream) -> TokenStream {
        if let Some(type_name) = self.variable_types.get(var_name) {
            if let Some(desc) = self.lookup_descriptor(ctx, type_name) {
                match desc {
                    TypeDescriptor::Primitive { .. }
                    | TypeDescriptor::Enumeration {
                        is_predefined: true, ..
                    }
                    | TypeDescriptor::Array { .. } => {}
                    _ => {
                        let type_ident = proc_macro2::Ident::new(type_name, proc_macro2::Span::call_site());
                        return quote! { #type_ident::from(#val) };
                    }
                }
            }
        }
        val
    }

    fn wrap_assign_with_cast(&self, ctx: &SemCtx, var_name: &str, val: TokenStream) -> TokenStream {
        if let Some(type_name) = self.variable_types.get(var_name) {
            if let Some(desc) = self.lookup_descriptor(ctx, type_name) {
                match desc {
                    TypeDescriptor::Primitive { .. }
                    | TypeDescriptor::Enumeration {
                        is_predefined: true, ..
                    }
                    | TypeDescriptor::Array { .. } => {}
                    _ => {
                        // 目标类型明确，Rust 可从赋值上下文推断，无需 turbofish
                        return quote! { (#val).cast() };
                    }
                }
            }
        }
        val
    }
}
