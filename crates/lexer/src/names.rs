use crate::token::TokenKind;
use std::fmt;

use phf::phf_map;

#[derive(PartialEq, PartialOrd, Clone, Copy, Debug)]
pub enum NameKind {
    NoName,
    ErrorName,
    NameOpAbs,
    NameOpAnd,
    NameOpMod,
    NameOpNot,
    NameOpOr,
    NameOpRem,
    NameOpXor,
    NameOpEq,
    NameOpNe,
    NameOpLt,
    NameOpLe,
    NameOpGt,
    NameOpGe,
    NameOpAdd,
    NameOpSubtract,
    NameOpConcat,
    NameOpMultiply,
    NameOpDivide,
    NameOpExpon,

    NameChar,
}

impl fmt::Display for NameKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match *self {
            NameKind::NoName => "NoName",
            NameKind::ErrorName => "ErrorName",
            NameKind::NameOpAbs => "NameOpAbs",
            NameKind::NameOpAnd => "NameOpAnd",
            NameKind::NameOpMod => "NameOpMod",
            NameKind::NameOpNot => "NameOpNot",
            NameKind::NameOpOr => "NameOpOr",
            NameKind::NameOpRem => "NameOpRem",
            NameKind::NameOpXor => "NameOpXor",
            NameKind::NameOpEq => "NameOpEq",
            NameKind::NameOpNe => "NameOpNe",
            NameKind::NameOpLt => "NameOpLt",
            NameKind::NameOpLe => "NameOpLe",
            NameKind::NameOpGt => "NameOpGt",
            NameKind::NameOpGe => "NameOpGe",
            NameKind::NameOpAdd => "NameOpAdd",
            NameKind::NameOpSubtract => "NameOpSubtract",
            NameKind::NameOpConcat => "NameOpConcat",
            NameKind::NameOpMultiply => "NameOpMultiply",
            NameKind::NameOpDivide => "NameOpDivide",
            NameKind::NameOpExpon => "NameOpExpon",
            NameKind::NameChar => "NameChar",
        };
        write!(f, "{}", s)
    }
}

static KEYWORD_MAP: phf::Map<&'static str, TokenKind> = phf_map! {
        "ABORT" => TokenKind::Abort,
        "ABS" => TokenKind::Abs,
        "ABSTRACT" => TokenKind::Abstract,
        "ACCEPT" => TokenKind::Accept,
        "ACCESS" => TokenKind::Access,
        "ALIASED" => TokenKind::Aliased,
        "ALL" => TokenKind::All,
        "AND" => TokenKind::And,
        "ARRAY" => TokenKind::Array,
        "AT" => TokenKind::At,
        "BEGIN" => TokenKind::Begin,
        "BODY" => TokenKind::Body,
        "CASE" => TokenKind::Case,
        "CONSTANT" => TokenKind::Constant,
        "DECLARE" => TokenKind::Declare,
        "DELAY" => TokenKind::Delay,
        "DELTA" => TokenKind::Delta,
        "DIGITS" => TokenKind::Digits,
        "DO" => TokenKind::Do,
        "ELSE" => TokenKind::Else,
        "ELSIF" => TokenKind::Elsif,
        "END" => TokenKind::End,
        "ENTRY" => TokenKind::Entry,
        "EXCEPTION" => TokenKind::Exception,
        "EXIT" => TokenKind::Exit,
        "FOR" => TokenKind::For,
        "FUNCTION" => TokenKind::Function,
        "GENERIC" => TokenKind::Generic,
        "GOTO" => TokenKind::Goto,
        "IF" => TokenKind::If,
        "IN" => TokenKind::In,
        "INTERFACE" => TokenKind::Interface,
        "IS" => TokenKind::Is,
        "LIMITED" => TokenKind::Limited,
        "LOOP" => TokenKind::Loop,
        "MOD" => TokenKind::Mod,
        "NEW" => TokenKind::New,
        "NOT" => TokenKind::Not,
        "NULL" => TokenKind::Null,
        "OF" => TokenKind::Of,
        "OR" => TokenKind::Or,
        "OTHERS" => TokenKind::Others,
        "OUT" => TokenKind::Out,
        "OVERRIDING" => TokenKind::Overriding,
        "PACKAGE" => TokenKind::Package,
        "PRAGMA" => TokenKind::Pragma,
        "PRIVATE" => TokenKind::Private,
        "PROCEDURE" => TokenKind::Procedure,
        "PROTECTED" => TokenKind::Protected,
        "RAISE" => TokenKind::Raise,
        "RANGE" => TokenKind::Range,
        "RECORD" => TokenKind::Record,
        "REM" => TokenKind::Rem,
        "RENAMES" => TokenKind::Renames,
        "REQUEUE" => TokenKind::Requeue,
        "RETURN" => TokenKind::Return,
        "REVERSE" => TokenKind::Reverse,
        "SELECT" => TokenKind::Select,
        "SEPARATE" => TokenKind::Separate,
        "SUBTYPE" => TokenKind::Subtype,
        "SYNCHRONIZED" => TokenKind::Synchronized,
        "TAGGED" => TokenKind::Tagged,
        "TASK" => TokenKind::Task,
        "TERMINATE" => TokenKind::Terminate,
        "THEN" => TokenKind::Then,
        "TYPE" => TokenKind::Type,
        "UNTIL" => TokenKind::Until,
        "USE" => TokenKind::Use,
        "WHEN" => TokenKind::When,
        "WHILE" => TokenKind::While,
        "WITH" => TokenKind::With,
        "XOR" => TokenKind::Xor,
};

pub fn keyword_to_token(keyword: &str) -> TokenKind {
    KEYWORD_MAP
        .get(keyword.to_uppercase().as_str())
        .unwrap_or(&TokenKind::NoToken)
        .clone()
}

pub fn is_reserved_keyword(keyword: &str) -> bool {
    if keyword.len() > 12 || keyword.len() < 2 {
        return false;
    }
    !matches!(keyword_to_token(keyword), TokenKind::NoToken)
}
