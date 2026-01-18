use crate::names::NameKind;

use std::ops::RangeInclusive;

#[rustfmt::skip]
#[derive(PartialEq, PartialOrd)]
#[derive(Clone)]
#[derive(Default)]
pub enum TokenKind {
    //  Token name                 Token type              Class(es)
    IntegerLiteral(String),     // numeric lit             Literal, Lit_Or_Name

    RealLiteral(String),        // numeric lit             Literal, Lit_Or_Name

    StringLiteral(String),      // string lit              Literal, Lit_Or_Name

    CharLiteral(char),          // char lit                Name, Literal, Lit_Or_Name

    OperatorSymbol(NameKind),   // op symbol               Name, Literal, Lit_Or_Name, Desig

    Identifier(String),         // identifier              Name, Lit_Or_Name, Desig

    DoubleAsterisk,             // **

    Ampersand,                  // &                       Binary_Addop
    Minus,                      // -                       Binary_Addop, Unary_Addop
    Plus,                       // +                       Binary_Addop, Unary_Addop

    Asterisk,                   // *                       Mulop
    Mod,                        // MOD                     Mulop
    Rem,                        // REM                     Mulop
    Slash,                      // /                       Mulop

    New,                        // NEW

    Abs,                        // ABS
    Others,                     // OTHERS
    Null,                       // NULL

    Dot,                        // .                       Namext
    Apostrophe,                 // '                       Namext

    LeftParen,                  // (                       Namext, Consk

    Delta,                      // DELTA                   Atkwd, Sterm, Consk
    Digits,                     // DIGITS                  Atkwd, Sterm, Consk
    Range,                      // RANGE                   Atkwd, Sterm, Consk

    RightParen,                 // )                       Sterm
    Comma,                      // ,                       Sterm

    And,                        // AND                     Logop, Sterm
    Or,                         // OR                      Logop, Sterm
    Xor,                        // XOR                     Logop, Sterm

    Less,                       // <                       Relop, Sterm
    Equal,                      // =                       Relop, Sterm
    Greater,                    // >                       Relop, Sterm
    NotEqual,                   // /=                      Relop, Sterm
    GreaterEqual,               // >=                      Relop, Sterm
    LessEqual,                  // <=                      Relop, Sterm

    In,                         // IN                      Relop, Sterm
    Not,                        // NOT                     Relop, Sterm

    Box,                        // <>                      Relop, Eterm, Sterm
    ColonEqual,                 // :=                      Eterm, Sterm
    Colon,                      // :                       Eterm, Sterm
    GreaterGreater,             // >>                      Eterm, Sterm

    Abstract,                   // ABSTRACT                Eterm, Sterm
    Access,                     // ACCESS                  Eterm, Sterm
    Aliased,                    // ALIASED                 Eterm, Sterm
    All,                        // ALL                     Eterm, Sterm
    Array,                      // ARRAY                   Eterm, Sterm
    At,                         // AT                      Eterm, Sterm
    Body,                       // BODY                    Eterm, Sterm
    Constant,                   // CONSTANT                Eterm, Sterm
    Do,                         // DO                      Eterm, Sterm
    Is,                         // IS                      Eterm, Sterm
    Interface,                  // INTERFACE               Eterm, Sterm
    Limited,                    // LIMITED                 Eterm, Sterm
    Of,                         // OF                      Eterm, Sterm
    Out,                        // OUT                     Eterm, Sterm
    Record,                     // RECORD                  Eterm, Sterm
    Renames,                    // RENAMES                 Eterm, Sterm
    Reverse,                    // REVERSE                 Eterm, Sterm
    Tagged,                     // TAGGED                  Eterm, Sterm
    Then,                       // THEN                    Eterm, Sterm

    LessLess,                   // <<                      Eterm, Sterm, After_SM

    Abort,                      // ABORT                   Eterm, Sterm, After_SM
    Accept,                     // ACCEPT                  Eterm, Sterm, After_SM
    Case,                       // CASE                    Eterm, Sterm, After_SM
    Delay,                      // DELAY                   Eterm, Sterm, After_SM
    Else,                       // ELSE                    Eterm, Sterm, After_SM
    Elsif,                      // ELSIF                   Eterm, Sterm, After_SM
    End,                        // END                     Eterm, Sterm, After_SM
    Exception,                  // EXCEPTION               Eterm, Sterm, After_SM
    Exit,                       // EXIT                    Eterm, Sterm, After_SM
    Goto,                       // GOTO                    Eterm, Sterm, After_SM
    If,                         // IF                      Eterm, Sterm, After_SM
    Pragma,                     // PRAGMA                  Eterm, Sterm, After_SM
    Raise,                      // RAISE                   Eterm, Sterm, After_SM
    Requeue,                    // REQUEUE                 Eterm, Sterm, After_SM
    Return,                     // RETURN                  Eterm, Sterm, After_SM
    Select,                     // SELECT                  Eterm, Sterm, After_SM
    Terminate,                  // TERMINATE               Eterm, Sterm, After_SM
    Until,                      // UNTIL                   Eterm, Sterm, After_SM
    When,                       // WHEN                    Eterm, Sterm, After_SM

    Begin,                      // BEGIN                   Eterm, Sterm, After_SM, Labeled_Stmt
    Declare,                    // DECLARE                 Eterm, Sterm, After_SM, Labeled_Stmt
    For,                        // FOR                     Eterm, Sterm, After_SM, Labeled_Stmt
    Loop,                       // LOOP                    Eterm, Sterm, After_SM, Labeled_Stmt
    While,                      // WHILE                   Eterm, Sterm, After_SM, Labeled_Stmt

    Entry,                      // ENTRY                   Eterm, Sterm, Declk, Deckn, After_SM
    Protected,                  // PROTECTED               Eterm, Sterm, Declk, Deckn, After_SM
    Task,                       // TASK                    Eterm, Sterm, Declk, Deckn, After_SM
    Type,                       // TYPE                    Eterm, Sterm, Declk, Deckn, After_SM
    Subtype,                    // SUBTYPE                 Eterm, Sterm, Declk, Deckn, After_SM
    Overriding,                 // OVERRIDING              Eterm, Sterm, Declk, Declk, After_SM
    Synchronized,               // SYNCHRONIZED            Eterm, Sterm, Declk, Deckn, After_SM
    Use,                        // USE                     Eterm, Sterm, Declk, Deckn, After_SM

    Function,                   // FUNCTION                Eterm, Sterm, Cunit, Declk, After_SM
    Generic,                    // GENERIC                 Eterm, Sterm, Cunit, Declk, After_SM
    Package,                    // PACKAGE                 Eterm, Sterm, Cunit, Declk, After_SM
    Procedure,                  // PROCEDURE               Eterm, Sterm, Cunit, Declk, After_SM

    Private,                    // PRIVATE                 Eterm, Sterm, Cunit, After_SM
    With,                       // WITH                    Eterm, Sterm, Cunit, After_SM
    Separate,                   // SEPARATE                Eterm, Sterm, Cunit, After_SM

    Eof,                        // End of file             Eterm, Sterm, Cterm, After_SM

    Semicolon,                  // ;                       Eterm, Sterm, Cterm

    Arrow,                      // =>                      Sterm, Cterm, Chtok

    VerticalBar,                // |                       Cterm, Sterm, Chtok

    DotDot,                     // ..                      Sterm, Chtok

    //  The following three entries are used only when scanning project
    //  files.
    Project,
    Extends,
    External,
    Comment(String),

    //  The following entry is used by the preprocessor and when scanning
    //  project files.
    EndOfLine,

    //  The following entry is used by the preprocessor
    Special(char),

    #[default]
    NoToken,
}

impl std::fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenKind::IntegerLiteral(s) => write!(f, "IntegerLiteral({})", s),
            TokenKind::RealLiteral(s) => write!(f, "RealLiteral({})", s),
            TokenKind::StringLiteral(s) => write!(f, "StringLiteral({})", s),
            TokenKind::CharLiteral(c) => write!(f, "CharLiteral('{}')", c),
            TokenKind::OperatorSymbol(k) => write!(f, "OperatorSymbol({:?})", k),
            TokenKind::Identifier(s) => write!(f, "Identifier({})", s),

            TokenKind::DoubleAsterisk => write!(f, "DoubleAsterisk"),
            TokenKind::Ampersand => write!(f, "Ampersand"),
            TokenKind::Minus => write!(f, "Minus"),
            TokenKind::Plus => write!(f, "Plus"),
            TokenKind::Asterisk => write!(f, "Asterisk"),
            TokenKind::Mod => write!(f, "Mod"),
            TokenKind::Rem => write!(f, "Rem"),
            TokenKind::Slash => write!(f, "Slash"),
            TokenKind::New => write!(f, "New"),
            TokenKind::Abs => write!(f, "Abs"),
            TokenKind::Others => write!(f, "Others"),
            TokenKind::Null => write!(f, "Null"),
            TokenKind::Dot => write!(f, "Dot"),
            TokenKind::Apostrophe => write!(f, "Apostrophe"),
            TokenKind::LeftParen => write!(f, "LeftParen"),
            TokenKind::Delta => write!(f, "Delta"),
            TokenKind::Digits => write!(f, "Digits"),
            TokenKind::Range => write!(f, "Range"),
            TokenKind::RightParen => write!(f, "RightParen"),
            TokenKind::Comma => write!(f, "Comma"),
            TokenKind::And => write!(f, "And"),
            TokenKind::Or => write!(f, "Or"),
            TokenKind::Xor => write!(f, "Xor"),
            TokenKind::Less => write!(f, "Less"),
            TokenKind::Equal => write!(f, "Equal"),
            TokenKind::Greater => write!(f, "Greater"),
            TokenKind::NotEqual => write!(f, "NotEqual"),
            TokenKind::GreaterEqual => write!(f, "GreaterEqual"),
            TokenKind::LessEqual => write!(f, "LessEqual"),
            TokenKind::In => write!(f, "In"),
            TokenKind::Not => write!(f, "Not"),
            TokenKind::Box => write!(f, "Box"),
            TokenKind::ColonEqual => write!(f, "ColonEqual"),
            TokenKind::Colon => write!(f, "Colon"),
            TokenKind::GreaterGreater => write!(f, "GreaterGreater"),
            TokenKind::Abstract => write!(f, "Abstract"),
            TokenKind::Access => write!(f, "Access"),
            TokenKind::Aliased => write!(f, "Aliased"),
            TokenKind::All => write!(f, "All"),
            TokenKind::Array => write!(f, "Array"),
            TokenKind::At => write!(f, "At"),
            TokenKind::Body => write!(f, "Body"),
            TokenKind::Constant => write!(f, "Constant"),
            TokenKind::Do => write!(f, "Do"),
            TokenKind::Is => write!(f, "Is"),
            TokenKind::Interface => write!(f, "Interface"),
            TokenKind::Limited => write!(f, "Limited"),
            TokenKind::Of => write!(f, "Of"),
            TokenKind::Out => write!(f, "Out"),
            TokenKind::Record => write!(f, "Record"),
            TokenKind::Renames => write!(f, "Renames"),
            TokenKind::Reverse => write!(f, "Reverse"),
            TokenKind::Tagged => write!(f, "Tagged"),
            TokenKind::Then => write!(f, "Then"),
            TokenKind::LessLess => write!(f, "LessLess"),
            TokenKind::Abort => write!(f, "Abort"),
            TokenKind::Accept => write!(f, "Accept"),
            TokenKind::Case => write!(f, "Case"),
            TokenKind::Delay => write!(f, "Delay"),
            TokenKind::Else => write!(f, "Else"),
            TokenKind::Elsif => write!(f, "Elsif"),
            TokenKind::End => write!(f, "End"),
            TokenKind::Exception => write!(f, "Exception"),
            TokenKind::Exit => write!(f, "Exit"),
            TokenKind::Goto => write!(f, "Goto"),
            TokenKind::If => write!(f, "If"),
            TokenKind::Pragma => write!(f, "Pragma"),
            TokenKind::Raise => write!(f, "Raise"),
            TokenKind::Requeue => write!(f, "Requeue"),
            TokenKind::Return => write!(f, "Return"),
            TokenKind::Select => write!(f, "Select"),
            TokenKind::Terminate => write!(f, "Terminate"),
            TokenKind::Until => write!(f, "Until"),
            TokenKind::When => write!(f, "When"),
            TokenKind::Begin => write!(f, "Begin"),
            TokenKind::Declare => write!(f, "Declare"),
            TokenKind::For => write!(f, "For"),
            TokenKind::Loop => write!(f, "Loop"),
            TokenKind::While => write!(f, "While"),
            TokenKind::Entry => write!(f, "Entry"),
            TokenKind::Protected => write!(f, "Protected"),
            TokenKind::Task => write!(f, "Task"),
            TokenKind::Type => write!(f, "Type"),
            TokenKind::Subtype => write!(f, "Subtype"),
            TokenKind::Overriding => write!(f, "Overriding"),
            TokenKind::Synchronized => write!(f, "Synchronized"),
            TokenKind::Use => write!(f, "Use"),
            TokenKind::Function => write!(f, "Function"),
            TokenKind::Generic => write!(f, "Generic"),
            TokenKind::Package => write!(f, "Package"),
            TokenKind::Procedure => write!(f, "Procedure"),
            TokenKind::Private => write!(f, "Private"),
            TokenKind::With => write!(f, "With"),
            TokenKind::Separate => write!(f, "Separate"),
            TokenKind::Eof => write!(f, "Eof"),
            TokenKind::Semicolon => write!(f, "Semicolon"),
            TokenKind::Arrow => write!(f, "Arrow"),
            TokenKind::VerticalBar => write!(f, "VerticalBar"),
            TokenKind::DotDot => write!(f, "DotDot"),
            TokenKind::Project => write!(f, "Project"),
            TokenKind::Extends => write!(f, "Extends"),
            TokenKind::External => write!(f, "External"),
            TokenKind::Comment(s) => write!(f, "Comment({})", s),
            TokenKind::EndOfLine => write!(f, "EndOfLine"),
            TokenKind::Special(c) => write!(f, "Special({})", c),
            TokenKind::NoToken => write!(f, "NoToken"),
        }
    }
}

pub const TOKEN_CLASS_NUMERIC_LITERAL: RangeInclusive<TokenKind> =
    TokenKind::IntegerLiteral(String::new())..=TokenKind::RealLiteral(String::new());
pub const TOKEN_CLASS_LITERAL: RangeInclusive<TokenKind> =
    TokenKind::IntegerLiteral(String::new())..=TokenKind::OperatorSymbol(NameKind::NoName);
