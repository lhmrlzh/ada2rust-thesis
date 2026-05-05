#![allow(dead_code, unused_variables, unused_assignments, unused_mut)]

mod codegen;
mod config;

use proc_macro;

use crate::codegen::common::CodeGen;
use crate::codegen::types::{
    ArrayGen, EnumerationGen, FloatingPointGen, ModularGen, RecordGen, SignedIntegerGen, SubtypeGen,
};
use crate::config::{
    ArrayConfig, EnumerationConfig, FloatingPointConfig, ModularConfig, RecordConfig, SignedIntegerConfig,
    SubtypeConfig,
};

/// 定义一个 Ada 枚举类型的过程宏。
///
/// 用法示例：
/// ```
/// define_enumeration!{
///     name = MyEnum,
///     elems = [A, B, C],
///     representation = u8,
/// }
/// ```
///
/// 参数说明：
/// - `name`: 枚举类型名称。
/// - `elems`: 枚举成员列表，必须是数组形式。
/// - `representation`: 存储表示类型，默认为 `u8`。
/// - `crate_path`: 可选，生成代码中 Ada runtime 路径前缀。
#[proc_macro]
pub fn define_enumeration(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    // 1. 解析配置
    let config = match EnumerationConfig::parse(input) {
        Ok(cfg) => cfg,
        Err(e) => return e.write_errors().into(),
    };

    // 2. 代码生成
    match EnumerationGen::generate(&config) {
        Ok(tokens) => tokens.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// 定义一个 Ada 有符号整数类型的过程宏。
///
/// 用法示例：
/// ```
/// define_signed_integer!{
///     name = MyInt,
///     range = [-100, 100],
///     inner_type = i16,
/// }
/// ```
///
/// 参数说明：
/// - `name`: 类型名称。
/// - `range`: 范围约束，必须是两个元素数组。
/// - `inner_type`: 真实存储类型。
/// - `crate_path`: 可选，生成代码中 Ada runtime 路径前缀。
#[proc_macro]
pub fn define_signed_integer(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    // 1. 解析配置
    let config = match SignedIntegerConfig::parse(input) {
        Ok(cfg) => cfg,
        Err(e) => return e.write_errors().into(),
    };

    // 2. 代码生成
    match SignedIntegerGen::generate(&config) {
        Ok(tokens) => tokens.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// 定义一个 Ada 模数类型的过程宏。
///
/// 用法示例：
/// ```
/// define_modular!{
///     name = MyMod,
///     modulus = 10,
///     inner_type = u16,
/// }
/// ```
///
/// 参数说明：
/// - `name`: 类型名称。
/// - `modulus`: 模数表达式。
/// - `inner_type`: 真实存储类型。
/// - `crate_path`: 可选，生成代码中 Ada runtime 路径前缀。
#[proc_macro]
pub fn define_modular(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    // 1. 解析配置
    let config = match ModularConfig::parse(input) {
        Ok(cfg) => cfg,
        Err(e) => return e.write_errors().into(),
    };

    // 2. 代码生成
    match ModularGen::generate(&config) {
        Ok(tokens) => tokens.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// 定义一个 Ada 浮点类型的过程宏。
///
/// 用法示例：
/// ```
/// define_floating_point!{
///     name = MyFloat,
///     digits = 11,
///     range = [-1.0, 1.0],
///     inner_type = f64,
/// }
/// ```
///
/// 参数说明：
/// - `name`: 类型名称。
/// - `digits`: 精度要求，必须为正整数。
/// - `range`: 可选范围约束，必须是两个元素数组。
/// - `inner_type`: 真实存储类型。
/// - `crate_path`: 可选，生成代码中 Ada runtime 路径前缀。
#[proc_macro]
pub fn define_floating_point(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    // 1. 解析配置
    let config = match FloatingPointConfig::parse(input) {
        Ok(cfg) => cfg,
        Err(e) => return e.write_errors().into(),
    };

    // 2. 代码生成
    match FloatingPointGen::generate(&config) {
        Ok(tokens) => tokens.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// 定义一个 Ada 数组类型的过程宏。
///
/// 用法示例：
/// ```
/// define_array!{
///     name = MyArray,
///     component_type = i32,
///     dim = 2,
///     shape = [3, 4],
///     offset = [1, 1],
/// }
/// ```
///
/// 参数说明：
/// - `name`: 类型名称。
/// - `component_type`: 数组元素类型。
/// - `dim`: 维度数，必须是正整数字面量。
/// - `shape`: 可选形状数组。
/// - `offset`: 可选下界偏移数组。
/// - `crate_path`: 可选，生成代码中 Ada runtime 路径前缀。
#[proc_macro]
pub fn define_array(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    // 1. 解析配置
    let config = match ArrayConfig::parse(input) {
        Ok(cfg) => cfg,
        Err(e) => return e.write_errors().into(),
    };

    // 2. 代码生成
    match ArrayGen::generate(&config) {
        Ok(tokens) => tokens.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// 定义一个 Ada record 类型的过程宏。
///
/// 用法示例：
/// ```
/// define_record!{
///     name = MyRecord,
///     discriminants = [[D, Boolean]],
///     components = [[X, Integer], [Y, Float]],
///     variant_part = [[D], [[X, Integer]], [[_, 0]]],
/// }
/// ```
///
/// 参数说明：
/// - `name`: 类型名称。
/// - `discriminants`: 判别式列表。
/// - `components`: 组件列表。
/// - `variant_part`: 可变部分，包含 scrutinees、component_pool 和 variants。
/// - `crate_path`: 可选，生成代码中 Ada runtime 路径前缀。
#[proc_macro]
pub fn define_record(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    // 1. 解析配置
    let config = match RecordConfig::parse(input) {
        Ok(cfg) => cfg,
        Err(e) => return e.write_errors().into(),
    };

    // 2. 代码生成
    match RecordGen::generate(&config) {
        Ok(tokens) => tokens.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// 定义一个 Ada 子类型的过程宏。
///
/// 用法示例：
/// ```
/// define_subtype!{
///     name = MySubtype,
///     type_path = BaseType,
///     type_from = SrcType,
///     type_kind = Enumeration,
///     range = [0, 10],
/// }
/// ```
///
/// 参数说明：
/// - `name`: 子类型名称。
/// - `type_path`: 要继承的目标类型路径。
/// - `type_from`: 来源类型路径。
/// - `type_kind`: 类型种类，可选：`Enumeration`, `SignedInteger`, `Modular`, `FloatingPoint`, `OrdinaryFixedPoint`, `DecimalFixedPoint`, `Array`, `Record`。
/// - `constraint`: 约束配置，包括 `range`, `digits`, `delta`, `index`, `derive`。
/// - `crate_path`: 可选，生成代码中 Ada runtime 路径前缀。
#[proc_macro]
pub fn define_subtype(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    // 1. 解析配置
    let config = match SubtypeConfig::parse(input) {
        Ok(cfg) => cfg,
        Err(e) => return e.write_errors().into(),
    };

    // 2. 代码生成
    match SubtypeGen::generate(&config) {
        Ok(tokens) => tokens.into(),
        Err(e) => e.to_compile_error().into(),
    }
}
