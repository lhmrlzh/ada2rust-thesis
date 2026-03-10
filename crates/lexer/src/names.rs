use std::ops::RangeInclusive;

use crate::token::Token;
use phf::phf_map;

#[derive(PartialEq, PartialOrd, Eq, Clone, Copy, Debug)]
pub enum OpKind {
    Error,
    OpAbs,
    OpAnd,
    OpMod,
    OpNot,
    OpOr,
    OpRem,
    OpXor,
    OpEq,
    OpNe,
    OpLt,
    OpLe,
    OpGt,
    OpGe,
    OpAdd,
    OpSubtract,
    OpConcat,
    OpMultiply,
    OpDivide,
    OpExpon,
}

impl std::fmt::Display for OpKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpKind::Error => write!(f, "Error"),
            OpKind::OpAbs => write!(f, "abs"),
            OpKind::OpAnd => write!(f, "and"),
            OpKind::OpMod => write!(f, "mod"),
            OpKind::OpNot => write!(f, "not"),
            OpKind::OpOr => write!(f, "or"),
            OpKind::OpRem => write!(f, "rem"),
            OpKind::OpXor => write!(f, "xor"),
            OpKind::OpEq => write!(f, "eq"),
            OpKind::OpNe => write!(f, "ne"),
            OpKind::OpLt => write!(f, "lt"),
            OpKind::OpLe => write!(f, "le"),
            OpKind::OpGt => write!(f, "gt"),
            OpKind::OpGe => write!(f, "ge"),
            OpKind::OpAdd => write!(f, "add"),
            OpKind::OpSubtract => write!(f, "sub"),
            OpKind::OpConcat => write!(f, "concat"),
            OpKind::OpMultiply => write!(f, "mul"),
            OpKind::OpDivide => write!(f, "div"),
            OpKind::OpExpon => write!(f, "exp"),
        }
    }
}

static KEYWORD_MAP: phf::Map<&'static str, Token> = phf_map! {
        "ABORT" => Token::Abort,
        "ABS" => Token::Abs,
        "ABSTRACT" => Token::Abstract,
        "ACCEPT" => Token::Accept,
        "ACCESS" => Token::Access,
        "ALIASED" => Token::Aliased,
        "ALL" => Token::All,
        "AND" => Token::And,
        "ARRAY" => Token::Array,
        "AT" => Token::At,
        "BEGIN" => Token::Begin,
        "BODY" => Token::Body,
        "CASE" => Token::Case,
        "CONSTANT" => Token::Constant,
        "DECLARE" => Token::Declare,
        "DELAY" => Token::Delay,
        "DELTA" => Token::Delta,
        "DIGITS" => Token::Digits,
        "DO" => Token::Do,
        "ELSE" => Token::Else,
        "ELSIF" => Token::Elsif,
        "END" => Token::End,
        "ENTRY" => Token::Entry,
        "EXCEPTION" => Token::Exception,
        "EXIT" => Token::Exit,
        "FOR" => Token::For,
        "FUNCTION" => Token::Function,
        "GENERIC" => Token::Generic,
        "GOTO" => Token::Goto,
        "IF" => Token::If,
        "IN" => Token::In,
        "INTERFACE" => Token::Interface,
        "IS" => Token::Is,
        "LIMITED" => Token::Limited,
        "LOOP" => Token::Loop,
        "MOD" => Token::Mod,
        "NEW" => Token::New,
        "NOT" => Token::Not,
        "NULL" => Token::Null,
        "OF" => Token::Of,
        "OR" => Token::Or,
        "OTHERS" => Token::Others,
        "OUT" => Token::Out,
        "OVERRIDING" => Token::Overriding,
        "PACKAGE" => Token::Package,
        "PRAGMA" => Token::Pragma,
        "PRIVATE" => Token::Private,
        "PROCEDURE" => Token::Procedure,
        "PROTECTED" => Token::Protected,
        "RAISE" => Token::Raise,
        "RANGE" => Token::Range,
        "RECORD" => Token::Record,
        "REM" => Token::Rem,
        "RENAMES" => Token::Renames,
        "REQUEUE" => Token::Requeue,
        "RETURN" => Token::Return,
        "REVERSE" => Token::Reverse,
        "SELECT" => Token::Select,
        "SEPARATE" => Token::Separate,
        "SUBTYPE" => Token::Subtype,
        "SYNCHRONIZED" => Token::Synchronized,
        "TAGGED" => Token::Tagged,
        "TASK" => Token::Task,
        "TERMINATE" => Token::Terminate,
        "THEN" => Token::Then,
        "TYPE" => Token::Type,
        "UNTIL" => Token::Until,
        "USE" => Token::Use,
        "WHEN" => Token::When,
        "WHILE" => Token::While,
        "WITH" => Token::With,
        "XOR" => Token::Xor,
};

pub fn keyword_to_token(keyword: &str) -> Token {
    KEYWORD_MAP
        .get(keyword.to_uppercase().as_str())
        .unwrap_or(&Token::NoToken)
        .clone()
}

pub fn is_reserved_keyword(keyword: &str) -> bool {
    if keyword.len() > 12 || keyword.len() < 2 {
        return false;
    }
    !matches!(keyword_to_token(keyword), Token::NoToken)
}

// Converted from Ada to Rust. GNAT-specific entries removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum AttributeKind {
    // illegal attribute
    Error,
    // no attribute
    Empty,

    // Ada95 RM defined attributes
    Access,
    Address,
    Aft,
    Alignment,
    BitOrder,
    BodyVersion,
    Callable,
    Caller,
    ComponentSize,
    Compose,
    Constrained,
    Count,
    Definite,
    Delta,
    Denorm,
    Digits,
    Exponent,
    ExternalTag,
    First,
    FirstBit,
    Fore,
    Identity,
    Last,
    LastBit,
    LeadingPart,
    Length,
    MachineEmax,
    MachineEmin,
    MachineMantissa,
    MachineOverflows,
    MachineRadix,
    MachineRounds,
    MaxSizeInStorageElements,
    ModelEmin,
    ModelEpsilon,
    ModelMantissa,
    ModelSmall,
    Modulus,
    PartitionId,
    Pos,
    Position,
    Range,
    Round,
    SafeFirst,
    SafeLast,
    Scale,
    Scaling,
    SignedZeros,
    Size,
    Small,
    StorageSize,
    Tag,
    Terminated,
    UnbiasedRounding,
    UncheckedAccess,
    Val,
    Valid,
    Version,
    WideWidth,
    Width,

    // Attributes that designate attributes returning renamable functions
    Adjacent,
    Ceiling,
    CopySign,
    Floor,
    Fraction,
    Image,
    Input,
    Machine,
    Max,
    Min,
    Model,
    Pred,
    Remainder,
    Rounding,
    Succ,
    Truncation,
    Value,
    WideImage,
    WideValue,

    // Attributes that designate procedures
    Output,
    Read,
    Write,

    // Remaining attributes (entities/types)
    StoragePool,

    Base,
    Class,
}

static ATTRIBUTE_MAP: phf::Map<&'static str, AttributeKind> = phf_map! {
    "ACCESS" => AttributeKind::Access,
    "ADDRESS" => AttributeKind::Address,
    "AFT" => AttributeKind::Aft,
    "ALIGNMENT" => AttributeKind::Alignment,
    "BIT_ORDER" => AttributeKind::BitOrder,
    "BODY_VERSION" => AttributeKind::BodyVersion,
    "CALLABLE" => AttributeKind::Callable,
    "CALLER" => AttributeKind::Caller,
    "COMPONENT_SIZE" => AttributeKind::ComponentSize,
    "COMPOSE" => AttributeKind::Compose,
    "CONSTRAINED" => AttributeKind::Constrained,
    "COUNT" => AttributeKind::Count,
    "DEFINITE" => AttributeKind::Definite,
    "DELTA" => AttributeKind::Delta,
    "DENORM" => AttributeKind::Denorm,
    "DIGITS" => AttributeKind::Digits,
    "EXPONENT" => AttributeKind::Exponent,
    "EXTERNAL_TAG" => AttributeKind::ExternalTag,
    "FIRST" => AttributeKind::First,
    "FIRST_BIT" => AttributeKind::FirstBit,
    "FORE" => AttributeKind::Fore,
    "IDENTITY" => AttributeKind::Identity,
    "LAST" => AttributeKind::Last,
    "LAST_BIT" => AttributeKind::LastBit,
    "LEADING_PART" => AttributeKind::LeadingPart,
    "LENGTH" => AttributeKind::Length,
    "MACHINE_EMAX" => AttributeKind::MachineEmax,
    "MACHINE_EMIN" => AttributeKind::MachineEmin,
    "MACHINE_MANTISSA" => AttributeKind::MachineMantissa,
    "MACHINE_OVERFLOWS" => AttributeKind::MachineOverflows,
    "MACHINE_RADIX" => AttributeKind::MachineRadix,
    "MACHINE_ROUNDS" => AttributeKind::MachineRounds,
    "MAX_SIZE_IN_STORAGE_ELEMENTS" => AttributeKind::MaxSizeInStorageElements,
    "MODEL_EMIN" => AttributeKind::ModelEmin,
    "MODEL_EPSILON" => AttributeKind::ModelEpsilon,
    "MODEL_MANTISSA" => AttributeKind::ModelMantissa,
    "MODEL_SMALL" => AttributeKind::ModelSmall,
    "MODULUS" => AttributeKind::Modulus,
    "PARTITION_ID" => AttributeKind::PartitionId,
    "POS" => AttributeKind::Pos,
    "POSITION" => AttributeKind::Position,
    "RANGE" => AttributeKind::Range,
    "ROUND" => AttributeKind::Round,
    "SAFE_FIRST" => AttributeKind::SafeFirst,
    "SAFE_LAST" => AttributeKind::SafeLast,
    "SCALE" => AttributeKind::Scale,
    "SCALING" => AttributeKind::Scaling,
    "SIGNED_ZEROS" => AttributeKind::SignedZeros,
    "SIZE" => AttributeKind::Size,
    "SMALL" => AttributeKind::Small,
    "STORAGE_SIZE" => AttributeKind::StorageSize,
    "TAG" => AttributeKind::Tag,
    "TERMINATED" => AttributeKind::Terminated,
    "UNBIASED_ROUNDING" => AttributeKind::UnbiasedRounding,
    "UNCHECKED_ACCESS" => AttributeKind::UncheckedAccess,
    "VAL" => AttributeKind::Val,
    "VALID" => AttributeKind::Valid,
    "VERSION" => AttributeKind::Version,
    "WIDE_WIDTH" => AttributeKind::WideWidth,
    "WIDTH" => AttributeKind::Width,
    "ADJACENT" => AttributeKind::Adjacent,
    "CEILING" => AttributeKind::Ceiling,
    "COPY_SIGN" => AttributeKind::CopySign,
    "FLOOR" => AttributeKind::Floor,
    "FRACTION" => AttributeKind::Fraction,
    "IMAGE" => AttributeKind::Image,
    "INPUT" => AttributeKind::Input,
    "MACHINE" => AttributeKind::Machine,
    "MAX" => AttributeKind::Max,
    "MIN" => AttributeKind::Min,
    "MODEL" => AttributeKind::Model,
    "PRED" => AttributeKind::Pred,
    "REMAINDER" => AttributeKind::Remainder,
    "ROUNDING" => AttributeKind::Rounding,
    "SUCC" => AttributeKind::Succ,
    "TRUNCATION" => AttributeKind::Truncation,
    "VALUE" => AttributeKind::Value,
    "WIDE_IMAGE" => AttributeKind::WideImage,
    "WIDE_VALUE" => AttributeKind::WideValue,
    "OUTPUT" => AttributeKind::Output,
    "READ" => AttributeKind::Read,
    "WRITE" => AttributeKind::Write,
    "STORAGE_POOL" => AttributeKind::StoragePool,
    "BASE" => AttributeKind::Base,
    "CLASS" => AttributeKind::Class,
};
const TYPE_ATTRIBUTE: RangeInclusive<AttributeKind> = AttributeKind::Base..=AttributeKind::Class;
const PROCEDURE_ATTRIBUTE: RangeInclusive<AttributeKind> = AttributeKind::Output..=AttributeKind::Write;

impl AttributeKind {
    #[inline]
    pub fn is_error(&self) -> bool {
        *self == AttributeKind::Error
    }

    // self版本
    #[inline]
    pub fn is_procedure_attribute(&self) -> bool {
        PROCEDURE_ATTRIBUTE.contains(self)
    }
    #[inline]
    pub fn is_type_attribute(&self) -> bool {
        TYPE_ATTRIBUTE.contains(self)
    }

    // str版本
    #[inline]
    pub fn is_attribute_name(name: &str) -> bool {
        ATTRIBUTE_MAP.get(name.to_uppercase().as_str()).is_some()
    }
    #[inline]
    pub fn is_type_attribute_name(name: &str) -> bool {
        TYPE_ATTRIBUTE.contains(&AttributeKind::from_name(name))
    }
    #[inline]
    pub fn from_name(name: &str) -> AttributeKind {
        if let Some(kind) = ATTRIBUTE_MAP.get(name.to_uppercase().as_str()) {
            kind.clone()
        } else {
            AttributeKind::Error
        }
    }
}

impl std::fmt::Display for AttributeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AttributeKind::Error => write!(f, "Error"),
            AttributeKind::Empty => write!(f, "Empty"),
            AttributeKind::Access => write!(f, "Access"),
            AttributeKind::Address => write!(f, "Address"),
            AttributeKind::Aft => write!(f, "Aft"),
            AttributeKind::Alignment => write!(f, "Alignment"),
            AttributeKind::BitOrder => write!(f, "Bit_Order"),
            AttributeKind::BodyVersion => write!(f, "Body_Version"),
            AttributeKind::Callable => write!(f, "Callable"),
            AttributeKind::Caller => write!(f, "Caller"),
            AttributeKind::ComponentSize => write!(f, "Component_Size"),
            AttributeKind::Compose => write!(f, "Compose"),
            AttributeKind::Constrained => write!(f, "Constrained"),
            AttributeKind::Count => write!(f, "Count"),
            AttributeKind::Definite => write!(f, "Definite"),
            AttributeKind::Delta => write!(f, "Delta"),
            AttributeKind::Denorm => write!(f, "Denorm"),
            AttributeKind::Digits => write!(f, "Digits"),
            AttributeKind::Exponent => write!(f, "Exponent"),
            AttributeKind::ExternalTag => write!(f, "External_Tag"),
            AttributeKind::First => write!(f, "First"),
            AttributeKind::FirstBit => write!(f, "First_Bit"),
            AttributeKind::Fore => write!(f, "Fore"),
            AttributeKind::Identity => write!(f, "Identity"),
            AttributeKind::Last => write!(f, "Last"),
            AttributeKind::LastBit => write!(f, "Last_Bit"),
            AttributeKind::LeadingPart => write!(f, "Leading_Part"),
            AttributeKind::Length => write!(f, "Length"),
            AttributeKind::MachineEmax => write!(f, "Machine_Emax"),
            AttributeKind::MachineEmin => write!(f, "Machine_Emin"),
            AttributeKind::MachineMantissa => write!(f, "Machine_Mantissa"),
            AttributeKind::MachineOverflows => write!(f, "Machine_Overflows"),
            AttributeKind::MachineRadix => write!(f, "Machine_Radix"),
            AttributeKind::MachineRounds => write!(f, "Machine_Rounds"),
            AttributeKind::MaxSizeInStorageElements => write!(f, "Max_Size_In_Storage_Elements"),
            AttributeKind::ModelEmin => write!(f, "Model_Emin"),
            AttributeKind::ModelEpsilon => write!(f, "Model_Epsilon"),
            AttributeKind::ModelMantissa => write!(f, "Model_Mantissa"),
            AttributeKind::ModelSmall => write!(f, "Model_Small"),
            AttributeKind::Modulus => write!(f, "Modulus"),
            AttributeKind::PartitionId => write!(f, "Partition_Id"),
            AttributeKind::Pos => write!(f, "Pos"),
            AttributeKind::Position => write!(f, "Position"),
            AttributeKind::Range => write!(f, "Range"),
            AttributeKind::Round => write!(f, "Round"),
            AttributeKind::SafeFirst => write!(f, "Safe_First"),
            AttributeKind::SafeLast => write!(f, "Safe_Last"),
            AttributeKind::Scale => write!(f, "Scale"),
            AttributeKind::Scaling => write!(f, "Scaling"),
            AttributeKind::SignedZeros => write!(f, "Signed_Zeros"),
            AttributeKind::Size => write!(f, "Size"),
            AttributeKind::Small => write!(f, "Small"),
            AttributeKind::StorageSize => write!(f, "Storage_Size"),
            AttributeKind::Tag => write!(f, "Tag"),
            AttributeKind::Terminated => write!(f, "Terminated"),
            AttributeKind::UnbiasedRounding => write!(f, "Unbiased_Rounding"),
            AttributeKind::UncheckedAccess => write!(f, "Unchecked_Access"),
            AttributeKind::Val => write!(f, "Val"),
            AttributeKind::Valid => write!(f, "Valid"),
            AttributeKind::Version => write!(f, "Version"),
            AttributeKind::WideWidth => write!(f, "Wide_Width"),
            AttributeKind::Width => write!(f, "Width"),
            AttributeKind::Adjacent => write!(f, "Adjacent"),
            AttributeKind::Ceiling => write!(f, "Ceiling"),
            AttributeKind::CopySign => write!(f, "Copy_Sign"),
            AttributeKind::Floor => write!(f, "Floor"),
            AttributeKind::Fraction => write!(f, "Fraction"),
            AttributeKind::Image => write!(f, "Image"),
            AttributeKind::Input => write!(f, "Input"),
            AttributeKind::Machine => write!(f, "Machine"),
            AttributeKind::Max => write!(f, "Max"),
            AttributeKind::Min => write!(f, "Min"),
            AttributeKind::Model => write!(f, "Model"),
            AttributeKind::Pred => write!(f, "Pred"),
            AttributeKind::Remainder => write!(f, "Remainder"),
            AttributeKind::Rounding => write!(f, "Rounding"),
            AttributeKind::Succ => write!(f, "Succ"),
            AttributeKind::Truncation => write!(f, "Truncation"),
            AttributeKind::Value => write!(f, "Value"),
            AttributeKind::WideImage => write!(f, "Wide_Image"),
            AttributeKind::WideValue => write!(f, "Wide_Value"),
            AttributeKind::Output => write!(f, "Output"),
            AttributeKind::Read => write!(f, "Read"),
            AttributeKind::Write => write!(f, "Write"),
            AttributeKind::StoragePool => write!(f, "Storage_Pool"),
            AttributeKind::Base => write!(f, "Base"),
            AttributeKind::Class => write!(f, "Class"),
        }
    }
}
