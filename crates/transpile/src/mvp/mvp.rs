use proc_macro2::TokenStream;

use parser::mem::NodeId;
use parser::parser::Parser;

use super::analyze::SemanticAnalyzer;
use super::context::SemCtx;
use super::generate::CodeGenerator;

/// MVP 生成的完整代码产物
pub struct GeneratedCode {
    /// 含注释的完整 Rust 源代码字符串
    pub source: String,
    /// 不含注释的 TokenStream（用于 syn 解析）
    pub tokens: TokenStream,
}

/// MVP 入口：协调分析 + 生成两个阶段。
pub struct MvpGenerator;

impl MvpGenerator {
    pub fn generate(parser: &Parser, node: NodeId) -> GeneratedCode {
        let mut ctx = SemCtx::new();
        SemanticAnalyzer::analyze(parser, &mut ctx, node);
        let mut cg = CodeGenerator::new();
        let source = cg.generate_cunit(parser, &ctx, node);
        let tokens = source.parse().unwrap_or_else(|_| TokenStream::new());
        GeneratedCode { source, tokens }
    }
}
