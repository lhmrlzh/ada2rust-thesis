use std::fmt;

/// 解析错误类型
#[derive(Debug, Clone)]
pub enum ParseError {
    /// 可恢复错误（触发 Resync）
    /// 在这种情况下，应该进行错误恢复，然后继续解析
    Resync,

    /// 致命错误（无法恢复）
    /// 在这种情况下，解析应该停止
    Fatal,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Resync => write!(f, "Parse Error Resync"),
            ParseError::Fatal => write!(f, "Parse Error Fatal"),
        }
    }
}

impl std::error::Error for ParseError {}
