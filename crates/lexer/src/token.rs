use std::ops::RangeInclusive;

use crate::names::OpKind;

use strum::EnumDiscriminants;
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Default, EnumDiscriminants)]
#[strum_discriminants(name(TokenKind))]
#[strum_discriminants(repr(u8))]
#[strum_discriminants(derive(Hash, PartialOrd, Ord))] 
pub enum Token {
    //  Token name                 Token type              Class(es)
    IntegerLiteral(String),     // numeric lit             Literal, Lit_Or_Name

    RealLiteral(String),        // numeric lit             Literal, Lit_Or_Name

    StringLiteral(String),      // string lit              Literal, Lit_Or_Name

    CharLiteral(char),          // char lit                Name, Literal, Lit_Or_Name

    OperatorSymbol(OpKind),     // op symbol               Name, Literal, Lit_Or_Name, Desig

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

impl Token {
    #[inline]
    pub fn get_name(&self) -> &String {
        match self {
            Token::Identifier(name) => name,
            _ => unimplemented!(),
        }
    }
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::IntegerLiteral(s) => write!(f, "integer_literal({})", s),
            Token::RealLiteral(s) => write!(f, "real_literal({})", s),
            Token::StringLiteral(s) => write!(f, "string_literal({})", s),
            Token::CharLiteral(c) => write!(f, "char_literal('{}')", c),
            Token::OperatorSymbol(k) => write!(f, "operator_symbol({:?})", k),
            Token::Identifier(s) => write!(f, "identifier({})", s),
            Token::DoubleAsterisk => write!(f, "double_asterisk"),
            Token::Ampersand => write!(f, "ampersand"),
            Token::Minus => write!(f, "minus"),
            Token::Plus => write!(f, "plus"),
            Token::Asterisk => write!(f, "asterisk"),
            Token::Mod => write!(f, "mod"),
            Token::Rem => write!(f, "rem"),
            Token::Slash => write!(f, "slash"),
            Token::New => write!(f, "new"),
            Token::Abs => write!(f, "abs"),
            Token::Others => write!(f, "others"),
            Token::Null => write!(f, "null"),
            Token::Dot => write!(f, "dot"),
            Token::Apostrophe => write!(f, "apostrophe"),
            Token::LeftParen => write!(f, "left_paren"),
            Token::Delta => write!(f, "delta"),
            Token::Digits => write!(f, "digits"),
            Token::Range => write!(f, "range"),
            Token::RightParen => write!(f, "right_paren"),
            Token::Comma => write!(f, "comma"),
            Token::And => write!(f, "and"),
            Token::Or => write!(f, "or"),
            Token::Xor => write!(f, "xor"),
            Token::Less => write!(f, "less"),
            Token::Equal => write!(f, "equal"),
            Token::Greater => write!(f, "greater"),
            Token::NotEqual => write!(f, "not_equal"),
            Token::GreaterEqual => write!(f, "greater_equal"),
            Token::LessEqual => write!(f, "less_equal"),
            Token::In => write!(f, "in"),
            Token::Not => write!(f, "not"),
            Token::Box => write!(f, "box"),
            Token::ColonEqual => write!(f, "colon_equal"),
            Token::Colon => write!(f, "colon"),
            Token::GreaterGreater => write!(f, "greater_greater"),
            Token::Abstract => write!(f, "abstract"),
            Token::Access => write!(f, "access"),
            Token::Aliased => write!(f, "aliased"),
            Token::All => write!(f, "all"),
            Token::Array => write!(f, "array"),
            Token::At => write!(f, "at"),
            Token::Body => write!(f, "body"),
            Token::Constant => write!(f, "constant"),
            Token::Do => write!(f, "do"),
            Token::Is => write!(f, "is"),
            Token::Interface => write!(f, "interface"),
            Token::Limited => write!(f, "limited"),
            Token::Of => write!(f, "of"),
            Token::Out => write!(f, "out"),
            Token::Record => write!(f, "record"),
            Token::Renames => write!(f, "renames"),
            Token::Reverse => write!(f, "reverse"),
            Token::Tagged => write!(f, "tagged"),
            Token::Then => write!(f, "then"),
            Token::LessLess => write!(f, "less_less"),
            Token::Abort => write!(f, "abort"),
            Token::Accept => write!(f, "accept"),
            Token::Case => write!(f, "case"),
            Token::Delay => write!(f, "delay"),
            Token::Else => write!(f, "else"),
            Token::Elsif => write!(f, "elsif"),
            Token::End => write!(f, "end"),
            Token::Exception => write!(f, "exception"),
            Token::Exit => write!(f, "exit"),
            Token::Goto => write!(f, "goto"),
            Token::If => write!(f, "if"),
            Token::Pragma => write!(f, "pragma"),
            Token::Raise => write!(f, "raise"),
            Token::Requeue => write!(f, "requeue"),
            Token::Return => write!(f, "return"),
            Token::Select => write!(f, "select"),
            Token::Terminate => write!(f, "terminate"),
            Token::Until => write!(f, "until"),
            Token::When => write!(f, "when"),
            Token::Begin => write!(f, "begin"),
            Token::Declare => write!(f, "declare"),
            Token::For => write!(f, "for"),
            Token::Loop => write!(f, "loop"),
            Token::While => write!(f, "while"),
            Token::Entry => write!(f, "entry"),
            Token::Protected => write!(f, "protected"),
            Token::Task => write!(f, "task"),
            Token::Type => write!(f, "type"),
            Token::Subtype => write!(f, "subtype"),
            Token::Overriding => write!(f, "overriding"),
            Token::Synchronized => write!(f, "synchronized"),
            Token::Use => write!(f, "use"),
            Token::Function => write!(f, "function"),
            Token::Generic => write!(f, "generic"),
            Token::Package => write!(f, "package"),
            Token::Procedure => write!(f, "procedure"),
            Token::Private => write!(f, "private"),
            Token::With => write!(f, "with"),
            Token::Separate => write!(f, "separate"),
            Token::Eof => write!(f, "eof"),
            Token::Semicolon => write!(f, "semicolon"),
            Token::Arrow => write!(f, "arrow"),
            Token::VerticalBar => write!(f, "vertical_bar"),
            Token::DotDot => write!(f, "dot_dot"),
            Token::Project => write!(f, "project"),
            Token::Extends => write!(f, "extends"),
            Token::External => write!(f, "external"),
            Token::Comment(s) => write!(f, "comment({})", s),
            Token::EndOfLine => write!(f, "end_of_line"),
            Token::Special(c) => write!(f, "special({})", c),
            Token::NoToken => write!(f, "no_token"),
        }
    }
}

/// Numeric literal
const TOKEN_CLASS_NUMERIC_LITERAL: RangeInclusive<TokenKind> = TokenKind::IntegerLiteral..=TokenKind::RealLiteral;
/// Literal
const TOKEN_CLASS_LITERAL: RangeInclusive<TokenKind> = TokenKind::IntegerLiteral..=TokenKind::OperatorSymbol;
const TOKEN_CLASS_LIT_OR_NAME: RangeInclusive<TokenKind> = TokenKind::IntegerLiteral..=TokenKind::Identifier;
/// Binary adding operator (& + -)
const TOKEN_CLASS_BINARY_ADDOP: RangeInclusive<TokenKind> = TokenKind::Ampersand..=TokenKind::Plus;
/// Unary adding operator (+ -)
const TOKEN_CLASS_UNARY_ADDOP: RangeInclusive<TokenKind> = TokenKind::Minus..=TokenKind::Plus;
/// Multiplying operator
const TOKEN_CLASS_MULOP: RangeInclusive<TokenKind> = TokenKind::Asterisk..=TokenKind::Slash;
/// Logical operator (and, or, xor)
const TOKEN_CLASS_LOGOP: RangeInclusive<TokenKind> = TokenKind::And..=TokenKind::Xor;
/// Relational operator (= /= < <= > >= not, in plus <> to catch misuse
/// of Pascal style not equal operator).
const TOKEN_CLASS_RELOP: RangeInclusive<TokenKind> = TokenKind::Less..=TokenKind::Box;
/// First token of name (4.1),
///   (identifier, char literal, operator symbol)
const TOKEN_CLASS_NAME: RangeInclusive<TokenKind> = TokenKind::CharLiteral..=TokenKind::Identifier;
/// Token which can be a Designator (identifier, operator symbol)
const TOKEN_CLASS_DESIG: RangeInclusive<TokenKind> = TokenKind::OperatorSymbol..=TokenKind::Identifier;
/// Name extension tokens. These are tokens which can appear immediately
/// after a name to extend it recursively (period, quote, left paren)
const TOKEN_CLASS_NAMEXT: RangeInclusive<TokenKind> = TokenKind::Dot..=TokenKind::LeftParen;
/// Keywords which can start constraint
///   (left paren, delta, digits, range)
const TOKEN_CLASS_CONSK: RangeInclusive<TokenKind> = TokenKind::LeftParen..=TokenKind::Range;
/// Expression terminators. These tokens can never appear within a simple
/// expression. This is used for error recovery purposes (if we encounter
/// an error in an expression, we simply scan to the next Eterm token).
const TOKEN_CLASS_ETERM: RangeInclusive<TokenKind> = TokenKind::ColonEqual..=TokenKind::Semicolon;
/// Simple_Expression terminators. A Simple_Expression must be followed
/// by a token in this class, or an error message is issued complaining
/// about a missing binary operator.
const TOKEN_CLASS_STERM: RangeInclusive<TokenKind> = TokenKind::Delta..=TokenKind::DotDot;
/// Attribute keywords. This class includes keywords which can be used
/// as an Attribute_Designator, namely DELTA, DIGITS and RANGE
const TOKEN_CLASS_ATKWD: RangeInclusive<TokenKind> = TokenKind::Delta..=TokenKind::Range;
/// Choice terminators. These tokens terminate a choice. This is used for
/// error recovery purposes (if we encounter an error in a Choice, we
/// simply scan to the next Cterm token).
const TOKEN_CLASS_CTERM: RangeInclusive<TokenKind> = TokenKind::Eof..=TokenKind::VerticalBar;
/// Tokens which can begin a compilation unit
const TOKEN_CLASS_CUNIT: RangeInclusive<TokenKind> = TokenKind::Function..=TokenKind::Separate;
/// Keywords which start a declaration
const TOKEN_CLASS_DECLK: RangeInclusive<TokenKind> = TokenKind::Entry..=TokenKind::Procedure;
/// Tokens which always, or almost always, appear after a semicolon. Used
/// in the Resync_Past_Semicolon routine to avoid gobbling up stuff when
/// a semicolon is missing. Of significance only for error recovery.
const TOKEN_CLASS_AFTER_SM: RangeInclusive<TokenKind> = TokenKind::LessLess..=TokenKind::Eof;
/// Tokens which start labeled statements
const TOKEN_CLASS_LABELED_STMT: RangeInclusive<TokenKind> = TokenKind::Begin..=TokenKind::While;

// Flag表，加速判断
const IS_RESERVED_KEYWORD: [bool; 181] = {
    const TABLE_SIZE: usize = 181; // TokenKind 的数量
    let mut table: [bool; TABLE_SIZE] = [false; TABLE_SIZE];

    // Tok_Mod .. Tok_Rem => True
    table[TokenKind::Mod as usize] = true;
    table[TokenKind::Rem as usize] = true;

    // Tok_New .. Tok_Null => True
    table[TokenKind::New as usize] = true;
    table[TokenKind::Abs as usize] = true;
    table[TokenKind::Others as usize] = true;
    table[TokenKind::Null as usize] = true;

    // Tok_Delta .. Tok_Range => True
    table[TokenKind::Delta as usize] = true;
    table[TokenKind::Digits as usize] = true;
    table[TokenKind::Range as usize] = true;

    // Tok_And .. Tok_Xor => True
    table[TokenKind::And as usize] = true;
    table[TokenKind::Or as usize] = true;
    table[TokenKind::Xor as usize] = true;

    // Tok_In .. Tok_Not => True
    table[TokenKind::In as usize] = true;
    table[TokenKind::Not as usize] = true;

    // Tok_Abstract .. Tok_Then => True
    table[TokenKind::Abstract as usize] = true;
    table[TokenKind::Access as usize] = true;
    table[TokenKind::Aliased as usize] = true;
    table[TokenKind::All as usize] = true;
    table[TokenKind::Array as usize] = true;
    table[TokenKind::At as usize] = true;
    table[TokenKind::Body as usize] = true;
    table[TokenKind::Constant as usize] = true;
    table[TokenKind::Do as usize] = true;
    table[TokenKind::Is as usize] = true;
    table[TokenKind::Interface as usize] = true;
    table[TokenKind::Limited as usize] = true;
    table[TokenKind::Of as usize] = true;
    table[TokenKind::Out as usize] = true;
    table[TokenKind::Record as usize] = true;
    table[TokenKind::Renames as usize] = true;
    table[TokenKind::Reverse as usize] = true;
    table[TokenKind::Tagged as usize] = true;
    table[TokenKind::Then as usize] = true;

    // Tok_Abort .. Tok_Separate => True
    table[TokenKind::Abort as usize] = true;
    table[TokenKind::Accept as usize] = true;
    table[TokenKind::Case as usize] = true;
    table[TokenKind::Delay as usize] = true;
    table[TokenKind::Else as usize] = true;
    table[TokenKind::Elsif as usize] = true;
    table[TokenKind::End as usize] = true;
    table[TokenKind::Exception as usize] = true;
    table[TokenKind::Exit as usize] = true;
    table[TokenKind::Goto as usize] = true;
    table[TokenKind::If as usize] = true;
    table[TokenKind::Pragma as usize] = true;
    table[TokenKind::Raise as usize] = true;
    table[TokenKind::Requeue as usize] = true;
    table[TokenKind::Return as usize] = true;
    table[TokenKind::Select as usize] = true;
    table[TokenKind::Terminate as usize] = true;
    table[TokenKind::Until as usize] = true;
    table[TokenKind::When as usize] = true;
    table[TokenKind::Begin as usize] = true;
    table[TokenKind::Declare as usize] = true;
    table[TokenKind::For as usize] = true;
    table[TokenKind::Loop as usize] = true;
    table[TokenKind::While as usize] = true;
    table[TokenKind::Entry as usize] = true;
    table[TokenKind::Protected as usize] = true;
    table[TokenKind::Task as usize] = true;
    table[TokenKind::Type as usize] = true;
    table[TokenKind::Subtype as usize] = true;
    table[TokenKind::Overriding as usize] = true;
    table[TokenKind::Synchronized as usize] = true;
    table[TokenKind::Use as usize] = true;
    table[TokenKind::Function as usize] = true;
    table[TokenKind::Generic as usize] = true;
    table[TokenKind::Package as usize] = true;
    table[TokenKind::Procedure as usize] = true;
    table[TokenKind::Private as usize] = true;
    table[TokenKind::With as usize] = true;
    table[TokenKind::Separate as usize] = true;

    table
};

impl Token {
    #[inline]
    pub fn kind(&self) -> TokenKind {
        TokenKind::try_from(self).unwrap_or(TokenKind::NoToken)
    }
    // 类型判定函数
    #[inline]
    pub fn is_token_class_numeric_literal(&self) -> bool {
        TOKEN_CLASS_NUMERIC_LITERAL.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_literal(&self) -> bool {
        TOKEN_CLASS_LITERAL.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_lit_or_name(&self) -> bool {
        TOKEN_CLASS_LIT_OR_NAME.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_binary_addop(&self) -> bool {
        TOKEN_CLASS_BINARY_ADDOP.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_unary_addop(&self) -> bool {
        TOKEN_CLASS_UNARY_ADDOP.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_mulop(&self) -> bool {
        TOKEN_CLASS_MULOP.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_logop(&self) -> bool {
        TOKEN_CLASS_LOGOP.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_relop(&self) -> bool {
        TOKEN_CLASS_RELOP.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_name(&self) -> bool {
        TOKEN_CLASS_NAME.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_desig(&self) -> bool {
        TOKEN_CLASS_DESIG.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_namext(&self) -> bool {
        TOKEN_CLASS_NAMEXT.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_consk(&self) -> bool {
        TOKEN_CLASS_CONSK.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_eterm(&self) -> bool {
        TOKEN_CLASS_ETERM.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_sterm(&self) -> bool {
        TOKEN_CLASS_STERM.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_atkwd(&self) -> bool {
        TOKEN_CLASS_ATKWD.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_cterm(&self) -> bool {
        TOKEN_CLASS_CTERM.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_cunit(&self) -> bool {
        TOKEN_CLASS_CUNIT.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_declk(&self) -> bool {
        TOKEN_CLASS_DECLK.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_after_sm(&self) -> bool {
        TOKEN_CLASS_AFTER_SM.contains(&self.kind())
    }
    #[inline]
    pub fn is_token_class_labeled_stmt(&self) -> bool {
        TOKEN_CLASS_LABELED_STMT.contains(&self.kind())
    }

    /// 检查是否是保留关键字（O(1) 数组查找）
    #[inline]
    pub fn is_reserved_keyword_token(&self) -> bool {
        let kind = self.kind();
        let kind_value = kind as u8 as usize;
        kind_value < IS_RESERVED_KEYWORD.len() && IS_RESERVED_KEYWORD[kind_value]
    }
}

impl TokenKind {
    // 类型判定函数
    #[inline]
    pub fn is_token_class_numeric_literal(&self) -> bool {
        TOKEN_CLASS_NUMERIC_LITERAL.contains(self)
    }
    #[inline]
    pub fn is_token_class_literal(&self) -> bool {
        TOKEN_CLASS_LITERAL.contains(self)
    }
    #[inline]
    pub fn is_token_class_lit_or_name(&self) -> bool {
        TOKEN_CLASS_LIT_OR_NAME.contains(self)
    }
    #[inline]
    pub fn is_token_class_binary_addop(&self) -> bool {
        TOKEN_CLASS_BINARY_ADDOP.contains(self)
    }
    #[inline]
    pub fn is_token_class_unary_addop(&self) -> bool {
        TOKEN_CLASS_UNARY_ADDOP.contains(self)
    }
    #[inline]
    pub fn is_token_class_mulop(&self) -> bool {
        TOKEN_CLASS_MULOP.contains(self)
    }
    #[inline]
    pub fn is_token_class_logop(&self) -> bool {
        TOKEN_CLASS_LOGOP.contains(self)
    }
    #[inline]
    pub fn is_token_class_relop(&self) -> bool {
        TOKEN_CLASS_RELOP.contains(self)
    }
    #[inline]
    pub fn is_token_class_name(&self) -> bool {
        TOKEN_CLASS_NAME.contains(self)
    }
    #[inline]
    pub fn is_token_class_desig(&self) -> bool {
        TOKEN_CLASS_DESIG.contains(self)
    }
    #[inline]
    pub fn is_token_class_namext(&self) -> bool {
        TOKEN_CLASS_NAMEXT.contains(self)
    }
    #[inline]
    pub fn is_token_class_consk(&self) -> bool {
        TOKEN_CLASS_CONSK.contains(self)
    }
    #[inline]
    pub fn is_token_class_eterm(&self) -> bool {
        TOKEN_CLASS_ETERM.contains(self)
    }
    #[inline]
    pub fn is_token_class_sterm(&self) -> bool {
        TOKEN_CLASS_STERM.contains(self)
    }
    #[inline]
    pub fn is_token_class_atkwd(&self) -> bool {
        TOKEN_CLASS_ATKWD.contains(self)
    }
    #[inline]
    pub fn is_token_class_cterm(&self) -> bool {
        TOKEN_CLASS_CTERM.contains(self)
    }
    #[inline]
    pub fn is_token_class_cunit(&self) -> bool {
        TOKEN_CLASS_CUNIT.contains(self)
    }
    #[inline]
    pub fn is_token_class_declk(&self) -> bool {
        TOKEN_CLASS_DECLK.contains(self)
    }
    #[inline]
    pub fn is_token_class_after_sm(&self) -> bool {
        TOKEN_CLASS_AFTER_SM.contains(self)
    }
    #[inline]
    pub fn is_token_class_labeled_stmt(&self) -> bool {
        TOKEN_CLASS_LABELED_STMT.contains(self)
    }

    #[inline]
    pub fn is_reserved_keyword_token(&self) -> bool {
        let kind_value = *self as usize;
        kind_value < IS_RESERVED_KEYWORD.len() && IS_RESERVED_KEYWORD[kind_value]
    }
}

impl std::fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenKind::IntegerLiteral => write!(f, "integer_literal"),
            TokenKind::RealLiteral => write!(f, "real_literal"),
            TokenKind::StringLiteral => write!(f, "string_literal"),
            TokenKind::CharLiteral => write!(f, "char_literal"),
            TokenKind::OperatorSymbol => write!(f, "operator_symbol"),
            TokenKind::Identifier => write!(f, "identifier"),
            TokenKind::DoubleAsterisk => write!(f, "double_asterisk"),
            TokenKind::Ampersand => write!(f, "ampersand"),
            TokenKind::Minus => write!(f, "minus"),
            TokenKind::Plus => write!(f, "plus"),
            TokenKind::Asterisk => write!(f, "asterisk"),
            TokenKind::Mod => write!(f, "mod"),
            TokenKind::Rem => write!(f, "rem"),
            TokenKind::Slash => write!(f, "slash"),
            TokenKind::New => write!(f, "new"),
            TokenKind::Abs => write!(f, "abs"),
            TokenKind::Others => write!(f, "others"),
            TokenKind::Null => write!(f, "null"),
            TokenKind::Dot => write!(f, "dot"),
            TokenKind::Apostrophe => write!(f, "apostrophe"),
            TokenKind::LeftParen => write!(f, "left_paren"),
            TokenKind::Delta => write!(f, "delta"),
            TokenKind::Digits => write!(f, "digits"),
            TokenKind::Range => write!(f, "range"),
            TokenKind::RightParen => write!(f, "right_paren"),
            TokenKind::Comma => write!(f, "comma"),
            TokenKind::And => write!(f, "and"),
            TokenKind::Or => write!(f, "or"),
            TokenKind::Xor => write!(f, "xor"),
            TokenKind::Less => write!(f, "less"),
            TokenKind::Equal => write!(f, "equal"),
            TokenKind::Greater => write!(f, "greater"),
            TokenKind::NotEqual => write!(f, "not_equal"),
            TokenKind::GreaterEqual => write!(f, "greater_equal"),
            TokenKind::LessEqual => write!(f, "less_equal"),
            TokenKind::In => write!(f, "in"),
            TokenKind::Not => write!(f, "not"),
            TokenKind::Box => write!(f, "box"),
            TokenKind::ColonEqual => write!(f, "colon_equal"),
            TokenKind::Colon => write!(f, "colon"),
            TokenKind::GreaterGreater => write!(f, "greater_greater"),
            TokenKind::Abstract => write!(f, "abstract"),
            TokenKind::Access => write!(f, "access"),
            TokenKind::Aliased => write!(f, "aliased"),
            TokenKind::All => write!(f, "all"),
            TokenKind::Array => write!(f, "array"),
            TokenKind::At => write!(f, "at"),
            TokenKind::Body => write!(f, "body"),
            TokenKind::Constant => write!(f, "constant"),
            TokenKind::Do => write!(f, "do"),
            TokenKind::Is => write!(f, "is"),
            TokenKind::Interface => write!(f, "interface"),
            TokenKind::Limited => write!(f, "limited"),
            TokenKind::Of => write!(f, "of"),
            TokenKind::Out => write!(f, "out"),
            TokenKind::Record => write!(f, "record"),
            TokenKind::Renames => write!(f, "renames"),
            TokenKind::Reverse => write!(f, "reverse"),
            TokenKind::Tagged => write!(f, "tagged"),
            TokenKind::Then => write!(f, "then"),
            TokenKind::LessLess => write!(f, "less_less"),
            TokenKind::Abort => write!(f, "abort"),
            TokenKind::Accept => write!(f, "accept"),
            TokenKind::Case => write!(f, "case"),
            TokenKind::Delay => write!(f, "delay"),
            TokenKind::Else => write!(f, "else"),
            TokenKind::Elsif => write!(f, "elsif"),
            TokenKind::End => write!(f, "end"),
            TokenKind::Exception => write!(f, "exception"),
            TokenKind::Exit => write!(f, "exit"),
            TokenKind::Goto => write!(f, "goto"),
            TokenKind::If => write!(f, "if"),
            TokenKind::Pragma => write!(f, "pragma"),
            TokenKind::Raise => write!(f, "raise"),
            TokenKind::Requeue => write!(f, "requeue"),
            TokenKind::Return => write!(f, "return"),
            TokenKind::Select => write!(f, "select"),
            TokenKind::Terminate => write!(f, "terminate"),
            TokenKind::Until => write!(f, "until"),
            TokenKind::When => write!(f, "when"),
            TokenKind::Begin => write!(f, "begin"),
            TokenKind::Declare => write!(f, "declare"),
            TokenKind::For => write!(f, "for"),
            TokenKind::Loop => write!(f, "loop"),
            TokenKind::While => write!(f, "while"),
            TokenKind::Entry => write!(f, "entry"),
            TokenKind::Protected => write!(f, "protected"),
            TokenKind::Task => write!(f, "task"),
            TokenKind::Type => write!(f, "type"),
            TokenKind::Subtype => write!(f, "subtype"),
            TokenKind::Overriding => write!(f, "overriding"),
            TokenKind::Synchronized => write!(f, "synchronized"),
            TokenKind::Use => write!(f, "use"),
            TokenKind::Function => write!(f, "function"),
            TokenKind::Generic => write!(f, "generic"),
            TokenKind::Package => write!(f, "package"),
            TokenKind::Procedure => write!(f, "procedure"),
            TokenKind::Private => write!(f, "private"),
            TokenKind::With => write!(f, "with"),
            TokenKind::Separate => write!(f, "separate"),
            TokenKind::Eof => write!(f, "eof"),
            TokenKind::Semicolon => write!(f, "semicolon"),
            TokenKind::Arrow => write!(f, "arrow"),
            TokenKind::VerticalBar => write!(f, "vertical_bar"),
            TokenKind::DotDot => write!(f, "dot_dot"),
            TokenKind::Project => write!(f, "project"),
            TokenKind::Extends => write!(f, "extends"),
            TokenKind::External => write!(f, "external"),
            TokenKind::Comment => write!(f, "comment"),
            TokenKind::EndOfLine => write!(f, "end_of_line"),
            TokenKind::Special => write!(f, "special"),
            TokenKind::NoToken => write!(f, "no_token"),
        }
    }
}
