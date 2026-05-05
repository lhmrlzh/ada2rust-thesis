use proc_macro2::TokenStream;
use quote::quote;

pub trait CodeGen {
    type Config;
    fn generate(config: &Self::Config) -> Result<TokenStream, CodeGenError>;
}

#[derive(Debug)]
pub enum CodeGenError {
    /// 配置不合法
    InvalidConfig(String),
    /// 代码生成失败
    GenerationFailed(String),
}

impl From<syn::Error> for CodeGenError {
    fn from(err: syn::Error) -> Self {
        CodeGenError::GenerationFailed(err.to_string())
    }
}

impl CodeGenError {
    pub fn to_compile_error(self) -> TokenStream {
        let msg = match self {
            CodeGenError::InvalidConfig(s) => format!("配置错误：{}", s),
            CodeGenError::GenerationFailed(s) => format!("代码生成失败：{}", s),
        };
        quote! {
            compile_error!(#msg);
        }
    }
}
