use std::io::Write;
use std::{hash::Hash, ops::RangeInclusive, usize};
use strum::EnumDiscriminants;

use lexer::names::{AttributeKind, OpKind};
use lexer::token::Token;

use crate::common::NO_LOC;
use crate::mem::NodeId;
use crate::names::PragmaKind;
use crate::parser::Parser;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Mode {
    #[default]
    In = 1,
    Out = 2,
    InOut = 3,
}

impl TryFrom<u8> for Mode {
    type Error = ();

    #[inline]
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Mode::In),
            2 => Ok(Mode::Out),
            3 => Ok(Mode::InOut),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, EnumDiscriminants)]
#[strum_discriminants(name(AstNodeKind))] // 自动生成名为 AstNodeKind 的 Enum
#[strum_discriminants(repr(u8))] // 加快比较
#[strum_discriminants(derive(Hash, PartialOrd, Ord))] // 派生用于 Range 比较的 trait
pub enum AstNode {
    UnusedAtStart,

    // RepresentationClause
    AtClause {
        identifier: NodeId,
        expression: NodeId,
    },
    ComponentClause {
        component_name: NodeId,
        position: NodeId,
        first_bit: NodeId,
        last_bit: NodeId,
    },
    EnumerationRepresentationClause {
        identifier: NodeId,
        array_aggregate: NodeId,
    },
    ModClause {
        expression: NodeId,
    },
    RecordRepresentationClause {
        identifier: NodeId,
        mod_clause: NodeId,
        component_clauses: Vec<NodeId>,
    },

    // RepresentationClause, HasChars
    AttributeDefinitionClause {
        name: NodeId,
        expression: NodeId,
        chars: AttributeKind,
    },

    // HasChars
    #[default]
    Empty,
    Pragma {
        name: PragmaKind,
        argument_associations: Vec<NodeId>,
    },
    PragmaArgumentAssociation {
        ident: String,
        expression: NodeId,
    },

    // HasEtype
    Error,

    // Entity, HasEtype, HasChars
    DefiningCharacterLiteral(char),
    DefiningIdentifier(String),
    DefiningOperatorSymbol(OpKind),

    // Subexpr, HasEtype, HasChars, HasEntity
    ExpandedName,

    // DirectName, Subexpr, HasEtype,
    // HasChars, HasEntity
    Identifier(String),
    OperatorSymbol(OpKind),

    // DirectName, Subexpr, HasEtype,
    // HasChars, HasEntity
    CharacterLiteral(char),

    // BinaryOp, Op, Subexpr,
    // HasEtype, HasChars, HasEntity
    OpAdd {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    OpConcat {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    OpExpon {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    OpSubtract {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },

    // BinaryOp, Op, Subexpr, HasTreatFixedAsInteger
    // HasEtype, HasChars, HasEntity
    OpDivide {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    OpMod {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    OpMultiply {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    OpRem {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },

    // BinaryOp, Op, Subexpr, HasEtype
    // HasEntity, HasChars, OpBoolean
    OpAnd {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },

    // BinaryOp, Op, Subexpr, HasEtype
    // HasEntity, HasChars, OpBoolean,
    // OpCompare
    OpEq {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    OpGe {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    OpGt {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    OpLe {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    OpLt {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    OpNe {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },

    // BinaryOp, Op, Subexpr, HasEtype
    // HasEntity, HasChars, OpBoolean
    OpOr {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    OpXor {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },

    // BinaryOp, Op, Subexpr, HasEtype,
    // OpShift, HasChars, HasEntity
    OpRotateLeft,
    OpRotateRight,
    OpShiftLeft,
    OpShiftRight,
    OpShiftRightArithmetic,

    // UnaryOp, Op, Subexpr, HasEtype,
    // HasChars, HasEntity
    OpAbs {
        right_opnd: NodeId,
    },
    OpMinus {
        right_opnd: NodeId,
    },
    OpNot {
        right_opnd: NodeId,
    },
    OpPlus {
        right_opnd: NodeId,
    },

    // Subexpr, HasEtype, HasEntity
    AttributeReference {
        prefix: NodeId,
        attribute_name: AttributeKind,
        expression: NodeId,
    },

    // Subexpr, HasEtype
    AndThen {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    ConditionalExpression,
    ExplicitDereference {
        prefix: NodeId,
    },
    FunctionCall {
        name: NodeId,
        parameter_associations: Vec<NodeId>,
    },
    In {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    IndexedComponent {
        prefix: NodeId,
        expressions: Vec<NodeId>,
    },
    IntegerLiteral(String),
    NotIn {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    Null,
    OrElse {
        left_opnd: NodeId,
        right_opnd: NodeId,
    },
    ProcedureCallStatement {
        name: NodeId,
        parameter_associations: Vec<NodeId>,
    },
    QualifiedExpression {
        subtype_mark: NodeId,
        expression: NodeId,
    },

    // RaiseXxxError, Subexpr, HasEtype
    RaiseConstraintError,
    RaiseProgramError,
    RaiseStorageError,

    // Subexpr, HasEtype
    Aggregate {
        expressions: Vec<NodeId>,
        component_associations: Vec<NodeId>,
        null_record_present: bool,
    },
    Allocator {
        expression: NodeId,
    },
    ExtensionAggregate {
        ancestor_part: NodeId,
        expressions: Vec<NodeId>,
        component_associations: Vec<NodeId>,
        null_record_present: bool,
    },
    Range {
        low_bound: NodeId,
        high_bound: NodeId,
    },
    RealLiteral(String),
    Reference,
    SelectedComponent {
        prefix: NodeId,
        selector_name: NodeId,
    },
    Slice {
        prefix: NodeId,
        discrete_range: NodeId,
    },
    StringLiteral(String),
    SubprogramInfo,
    TypeConversion,
    UncheckedExpression,
    UncheckedTypeConversion,

    // HasEtype
    SubtypeIndication {
        subtype_mark: NodeId,
        constraint: NodeId,
    },

    // Declaration
    ComponentDeclaration {
        defining_identifier: NodeId,
        component_definition: NodeId,
        expression: NodeId,
    },
    EntryDeclaration {
        defining_identifier: NodeId,
        discrete_subtype_definition: NodeId,
        parameter_specifications: Vec<NodeId>,
    },
    FormalObjectDeclaration {
        defining_identifier: NodeId,
        mode: Mode,
        subtype_mark: NodeId,
        expression: NodeId,
    },
    FormalTypeDeclaration {
        defining_identifier: NodeId,
        unknown_discriminants_present: bool,
        discriminant_specifications: Vec<NodeId>,
        formal_type_definition: NodeId,
    },
    FullTypeDeclaration {
        defining_identifier: NodeId,
        discriminant_specifications: Vec<NodeId>,
        type_definition: NodeId,
    },
    IncompleteTypeDeclaration {
        defining_identifier: NodeId,
        discriminant_specifications: Vec<NodeId>,
        unknown_discriminants_present: bool,
    },
    LoopParameterSpecification {
        defining_identifier: NodeId,
        discrete_subtype_definition: NodeId,
        reverse_present: bool,
    },
    ObjectDeclaration {
        defining_identifier: NodeId,
        object_definition: NodeId,
        expression: NodeId,
        aliased_present: bool,
        constant_present: bool,
    },
    ProtectedTypeDeclaration {
        defining_identifier: NodeId,
        discriminant_specifications: Vec<NodeId>,
        protected_definition: NodeId,
    },
    PrivateExtensionDeclaration {
        defining_identifier: NodeId,
        discriminant_specifications: Vec<NodeId>,
        subtype_indication: NodeId,
        unknown_discriminants_present: bool,
        abstract_present: bool,
    },
    PrivateTypeDeclaration {
        defining_identifier: NodeId,
        discriminant_specifications: Vec<NodeId>,
        unknown_discriminants_present: bool,
        abstract_present: bool,
        tagged_present: bool,
        limited_present: bool,
    },
    SubtypeDeclaration {
        defining_identifier: NodeId,
        subtype_indication: NodeId,
    },

    // SubprogramSpecification, Declaration
    FunctionSpecification {
        defining_unit_name: NodeId,
        parameter_specifications: Vec<NodeId>,
        subtype_mark: NodeId,
    },
    ProcedureSpecification {
        defining_unit_name: NodeId,
        parameter_specifications: Vec<NodeId>,
    },

    // (nothing special)
    EntryIndexSpecification {
        defining_identifier: NodeId,
        discrete_subtype_definition: NodeId,
    },
    FreezeEntity,

    // AccessToSubprogramDefinition
    AccessFunctionDefinition {
        parameter_specifications: Vec<NodeId>,
        subtype_mark: NodeId,
        protected_present: bool,
    },
    AccessProcedureDefinition {
        parameter_specifications: Vec<NodeId>,
        protected_present: bool,
    },

    // LaterDeclItem,
    TaskTypeDeclaration {
        defining_identifier: NodeId,
        discriminant_specifications: Vec<NodeId>,
        task_definition: NodeId,
    },

    // BodyStub, LaterDeclItem
    PackageBodyStub {
        defining_identifier: NodeId,
    },
    ProtectedBodyStub {
        defining_identifier: NodeId,
    },
    SubprogramBodyStub {
        specification: NodeId,
    },
    TaskBodyStub {
        defining_identifier: NodeId,
    },

    // GenericInstantiation, LaterDeclItem
    FunctionInstantiation {
        defining_unit_name: NodeId,
        name: NodeId,
        generic_associations: Vec<NodeId>,
    },
    PackageInstantiation {
        defining_unit_name: NodeId,
        name: NodeId,
        generic_associations: Vec<NodeId>,
    },
    ProcedureInstantiation {
        defining_unit_name: NodeId,
        name: NodeId,
        generic_associations: Vec<NodeId>,
    },

    // UnitBody, LaterDeclItem, ProperBody
    PackageBody {
        defining_unit_name: NodeId,
        declarations: Vec<NodeId>,
        handled_statement_sequence: NodeId,
        bad_is_detected: bool,
    },
    SubprogramBody {
        specification: NodeId,
        declarations: Vec<NodeId>,
        handled_statement_sequence: NodeId,
        bad_is_detected: bool,
    },

    // LaterDeclItem, ProperBody
    ProtectedBody {
        defining_identifier: NodeId,
        declarations: Vec<NodeId>,
    },
    TaskBody {
        defining_identifier: NodeId,
        declarations: Vec<NodeId>,
        handled_statement_sequence: NodeId,
        bad_is_detected: bool,
    },

    // LaterDeclItem
    ImplicitLabelDeclaration,
    PackageDeclaration {
        specification: NodeId,
    },
    SingleTaskDeclaration {
        defining_identifier: NodeId,
        task_definition: NodeId,
    },
    SubprogramDeclaration {
        specification: NodeId,
    },
    UsePackageClause {
        names: Vec<NodeId>,
    },

    // GenericDeclaration, LaterDeclItem
    GenericPackageDeclaration {
        specification: NodeId,
        generic_formal_declarations: Vec<NodeId>,
    },
    GenericSubprogramDeclaration {
        specification: NodeId,
        generic_formal_declarations: Vec<NodeId>,
    },

    // ArrayTypeDefinition
    ConstrainedArrayDefinition {
        discrete_subtype_definitions: Vec<NodeId>,
        component_definition: NodeId,
    },
    UnconstrainedArrayDefinition {
        subtype_marks: Vec<NodeId>,
        component_definition: NodeId,
    },

    // RenamingDeclaration
    ExceptionRenamingDeclaration {
        defining_identifier: NodeId,
        name: NodeId,
    },
    ObjectRenamingDeclaration {
        defining_identifier: NodeId,
        subtype_mark: NodeId,
        name: NodeId,
    },
    PackageRenamingDeclaration {
        defining_unit_name: NodeId,
        name: NodeId,
    },
    SubprogramRenamingDeclaration {
        name: NodeId,
        specification: NodeId,
    },

    // GenericRenamingDeclarations, RenamingDeclaration
    GenericFunctionRenamingDeclaration {
        defining_unit_name: NodeId,
        name: NodeId,
    },
    GenericPackageRenamingDeclaration {
        defining_unit_name: NodeId,
        name: NodeId,
    },
    GenericProcedureRenamingDeclaration {
        defining_unit_name: NodeId,
        name: NodeId,
    },

    // StatementOtherThanProcedureCall
    AbortStatement {
        names: Vec<NodeId>,
    },
    AcceptStatement {
        entry_direct_name: NodeId,
        parameter_specifications: Vec<NodeId>,
        entry_index: NodeId,
        handled_statement_sequence: NodeId,
    },
    AssignmentStatement {
        name: NodeId,
        expression: NodeId,
    },
    AsynchronousSelect {
        triggering_alternative: NodeId,
        abortable_part: NodeId,
    },
    BlockStatement {
        identifier: NodeId,
        declarations: Vec<NodeId>,
        handled_statement_sequence: NodeId,
        has_created_identifier: bool,
        bad_is_detected: bool,
    },
    CaseStatement {
        expression: NodeId,
        alternatives: Vec<NodeId>,
    },
    CodeStatement {
        expression: NodeId,
    },
    ConditionalEntryCall {
        entry_call_alternative: NodeId,
        else_statements: Vec<NodeId>,
    },
    DelayRelativeStatement {
        expression: NodeId,
    },
    DelayUntilStatement {
        expression: NodeId,
    },
    EntryCallStatement,
    FreeStatement,
    GotoStatement {
        name: NodeId,
    },
    LoopStatement {
        identifier: NodeId,
        iteration_scheme: NodeId,
        statements: Vec<NodeId>,
        has_created_identifier: bool,
    },
    NullStatement,
    RaiseStatement {
        name: NodeId,
    },
    RequeueStatement {
        name: NodeId,
        abort_present: bool,
    },
    ReturnStatement {
        expression: NodeId,
    },
    SelectiveAccept {
        selective_alternatives: Vec<NodeId>,
        else_statements: Vec<NodeId>,
    },
    TimedEntryCall {
        entry_call_alternative: NodeId,
        delay_alternative: NodeId,
    },

    // StatementOtherThanProcedureCall, HasCondition
    ExitStatement {
        name: NodeId,
        condition: NodeId,
    },
    IfStatement {
        condition: NodeId,
        then_statements: Vec<NodeId>,
        elsif_parts: Vec<NodeId>,
        else_statements: Vec<NodeId>,
    },

    // HasCondition
    AcceptAlternative {
        accept_statement: NodeId,
        statements: Vec<NodeId>,
        condition: NodeId,
    },
    DelayAlternative {
        delay_statement: NodeId,
        statements: Vec<NodeId>,
        condition: NodeId,
    },
    ElsifPart {
        condition: NodeId,
        then_statements: Vec<NodeId>,
    },
    EntryBodyFormalPart {
        entry_index_specification: NodeId,
        parameter_specifications: Vec<NodeId>,
        condition: NodeId,
    },
    IterationScheme {
        condition: NodeId,
        loop_parameter_specification: NodeId,
    },
    // NOTE: 这么设计的主要原因是将 [guard] 部分的条件给包含进来以降低 AST 复杂度
    TerminateAlternative {
        condition: NodeId,
    },

    // Other nodes (not part of any subtype class)
    AbortablePart {
        statements: Vec<NodeId>,
    },
    AbstractSubprogramDeclaration {
        specification: NodeId,
    },
    AccessDefinition {
        subtype_mark: NodeId,
    },
    AccessToObjectDefinition {
        subtype_indication: NodeId,
        all_present: bool,
        constant_present: bool,
    },
    CaseStatementAlternative {
        discrete_choices: Vec<NodeId>,
        statements: Vec<NodeId>,
    },
    CompilationUnit {
        context_items: Vec<NodeId>,
        unit: NodeId,
        aux_decls_node: NodeId,
        private_present: bool,
    },
    CompilationUnitAux,
    ComponentAssociation {
        choices: Vec<NodeId>,
        expression: NodeId,
    },
    ComponentDefinition {
        subtype_indication: NodeId,
        aliased_present: bool,
    },
    ComponentList {
        component_items: Vec<NodeId>,
        variant_part: NodeId,
        null_present: bool,
    },
    DerivedTypeDefinition {
        subtype_indication: NodeId,
        record_extension_part: NodeId,
        abstract_present: bool,
    },
    DecimalFixedPointDefinition {
        delta_expression: NodeId,
        digits_expression: NodeId,
        real_range_specification: NodeId,
    },
    DefiningProgramUnitName {
        name: NodeId,
        defining_identifier: NodeId,
    },
    DeltaConstraint {
        delta_expression: NodeId,
        range_constraint: NodeId,
    },
    Designator {
        name: NodeId,
        identifier: NodeId,
    },
    DigitsConstraint {
        digits_expression: NodeId,
        range_constraint: NodeId,
    },
    DiscriminantAssociation {
        selector_names: Vec<NodeId>,
        expression: NodeId,
    },
    DiscriminantSpecification {
        defining_identifier: NodeId,
        discriminant_type: NodeId,
        expression: NodeId,
    },
    EnumerationTypeDefinition {
        literals: Vec<NodeId>,
    },
    EntryBody {
        defining_identifier: NodeId,
        entry_body_formal_part: NodeId,
        condition: NodeId,
        declarations: Vec<NodeId>,
        handled_statement_sequence: NodeId,
        bad_is_detected: bool,
    },
    EntryCallAlternative {
        entry_call_statement: NodeId,
        statements: Vec<NodeId>,
    },
    ExceptionDeclaration {
        defining_identifier: NodeId,
    },
    ExceptionHandler {
        exception_choices: Vec<NodeId>,
        choice_parameter: NodeId,
        statements: Vec<NodeId>,
    },
    FloatingPointDefinition {
        digits_expression: NodeId,
        real_range_specification: NodeId,
    },
    FormalSubprogramDeclaration {
        specification: NodeId,
        default_name: NodeId,
        box_present: bool,
    },
    FormalDecimalFixedPointDefinition,
    FormalDerivedTypeDefinition {
        subtype_mark: NodeId,
        abstract_present: bool,
        private_present: bool,
    },
    FormalDiscreteTypeDefinition,
    FormalFloatingPointDefinition,
    FormalModularTypeDefinition,
    FormalOrdinaryFixedPointDefinition,
    FormalPackageDeclaration {
        defining_identifier: NodeId,
        name: NodeId,
        generic_associations: Vec<NodeId>,
        box_present: bool,
    },
    FormalPrivateTypeDefinition {
        abstract_present: bool,
        tagged_present: bool,
        limited_present: bool,
    },
    FormalSignedIntegerTypeDefinition,
    GenericAssociation {
        selector_name: NodeId,
        explicit_generic_actual_parameter: NodeId,
    },
    HandledSequenceOfStatements {
        statements: Vec<NodeId>,
        exception_handlers: Vec<NodeId>,
    },
    IndexOrDiscriminantConstraint {
        constraints: Vec<NodeId>,
    },
    ItypeReference,
    Label {
        identifier: NodeId,
    },
    ModularTypeDefinition {
        expression: NodeId,
    },
    NumberDeclaration {
        defining_identifier: NodeId,
        expression: NodeId,
    },
    OrdinaryFixedPointDefinition {
        delta_expression: NodeId,
        real_range_specification: NodeId,
    },
    OthersChoice,
    PackageSpecification {
        defining_unit_name: NodeId,
        visible_declarations: Vec<NodeId>,
        private_declarations: Vec<NodeId>,
    },
    ParameterAssociation {
        selector_name: NodeId,
        explicit_actual_parameter: NodeId,
    },
    ParameterSpecification {
        defining_identifier: NodeId,
        parameter_type: NodeId,
        mode: Option<Mode>,
        expression: NodeId,
    },
    ProtectedDefinition {
        visible_declarations: Vec<NodeId>,
        private_declarations: Vec<NodeId>,
    },
    RangeConstraint {
        range_expression: NodeId,
    },
    RealRangeSpecification {
        low_bound: NodeId,
        high_bound: NodeId,
    },
    RecordDefinition {
        component_list: NodeId,
        null_present: bool,
        abstract_present: bool,
        tagged_present: bool,
        limited_present: bool,
    },
    SignedIntegerTypeDefinition {
        low_bound: NodeId,
        high_bound: NodeId,
    },
    SingleProtectedDeclaration {
        defining_identifier: NodeId,
        protected_definition: NodeId,
    },
    Subunit {
        name: NodeId,
        proper_body: NodeId,
    },
    TaskDefinition {
        visible_declarations: Vec<NodeId>,
        private_declarations: Vec<NodeId>,
    },
    TriggeringAlternative {
        triggering_statement: NodeId,
        statements: Vec<NodeId>,
    },
    UseTypeClause {
        subtype_marks: Vec<NodeId>,
    },
    ValidateUncheckedConversion,
    Variant {
        discrete_choices: Vec<NodeId>,
        component_list: NodeId,
    },
    VariantPart {
        name: NodeId,
        variants: Vec<NodeId>,
    },
    WithClause {
        name: NodeId,
    },
    WithTypeClause,
    UnusedAtEnd,
}

impl AstNode {
    pub fn from_token(token: &Token) -> AstNode {
        match token {
            Token::Identifier(ident) => AstNode::Identifier(ident.clone()),
            Token::OperatorSymbol(op_kind) => AstNode::OperatorSymbol(op_kind.clone()),
            Token::CharLiteral(c) => AstNode::CharacterLiteral(c.clone()),
            Token::IntegerLiteral(num) => AstNode::IntegerLiteral(num.clone()),
            Token::RealLiteral(num) => AstNode::RealLiteral(num.clone()),
            Token::StringLiteral(num) => AstNode::StringLiteral(num.clone()),
            token => todo!("token: {} not implemented!", token),
        }
    }

    pub fn make_binary_op(op: AstNodeKind, left_opnd: NodeId, right_opnd: NodeId) -> AstNode {
        match op {
            AstNodeKind::Empty => AstNode::Empty,
            // LogOp
            AstNodeKind::OpAnd => AstNode::OpAnd { left_opnd, right_opnd },
            AstNodeKind::OpOr => AstNode::OpOr { left_opnd, right_opnd },
            AstNodeKind::OpXor => AstNode::OpXor { left_opnd, right_opnd },
            AstNodeKind::AndThen => AstNode::AndThen { left_opnd, right_opnd },
            AstNodeKind::OrElse => AstNode::OrElse { left_opnd, right_opnd },
            // RelOp
            AstNodeKind::OpLt => AstNode::OpLt { left_opnd, right_opnd },
            AstNodeKind::OpEq => AstNode::OpEq { left_opnd, right_opnd },
            AstNodeKind::OpGt => AstNode::OpGt { left_opnd, right_opnd },
            AstNodeKind::OpNe => AstNode::OpNe { left_opnd, right_opnd },
            AstNodeKind::OpGe => AstNode::OpGe { left_opnd, right_opnd },
            AstNodeKind::OpLe => AstNode::OpLe { left_opnd, right_opnd },
            AstNodeKind::In => AstNode::In { left_opnd, right_opnd },
            AstNodeKind::NotIn => AstNode::NotIn { left_opnd, right_opnd },
            // MulOp
            AstNodeKind::OpMultiply => AstNode::OpMultiply { left_opnd, right_opnd },
            AstNodeKind::OpMod => AstNode::OpMod { left_opnd, right_opnd },
            AstNodeKind::OpRem => AstNode::OpRem { left_opnd, right_opnd },
            AstNodeKind::OpDivide => AstNode::OpDivide { left_opnd, right_opnd },
            // AddOp
            AstNodeKind::OpConcat => AstNode::OpConcat { left_opnd, right_opnd },
            AstNodeKind::OpSubtract => AstNode::OpSubtract { left_opnd, right_opnd },
            AstNodeKind::OpAdd => AstNode::OpAdd { left_opnd, right_opnd },
            _ => todo!("unhandled!"),
        }
    }

    pub fn make_unary_op(op: AstNodeKind, right_opnd: NodeId) -> AstNode {
        match op {
            AstNodeKind::OpMinus => AstNode::OpMinus { right_opnd },
            AstNodeKind::OpPlus => AstNode::OpPlus { right_opnd },
            _ => todo!("unhandled!"),
        }
    }

    #[inline]
    pub fn empty() -> AstNode {
        AstNode::Empty
    }

    #[inline]
    pub fn kind(&self) -> AstNodeKind {
        self.into()
    }

    pub fn get_chars(&self) -> String {
        // XXX：考虑到比较的效率问题，似乎后续换成专用的 NameEnum 会比较好
        match self {
            // Has_Chars
            AstNode::AttributeDefinitionClause { chars, .. } => chars.to_string(),
            AstNode::Empty => "".to_string(),
            AstNode::Pragma { name, .. } => name.to_string(),
            AstNode::PragmaArgumentAssociation { ident, .. } => ident.to_string(),
            AstNode::Error => "error".to_string(),
            AstNode::DefiningCharacterLiteral(name) => name.to_string(),
            AstNode::DefiningIdentifier(name) => name.to_string(),
            AstNode::DefiningOperatorSymbol(name) => name.to_string(),
            AstNode::ExpandedName => "expanded_name".to_string(),
            AstNode::Identifier(name) => name.to_string(),
            AstNode::OperatorSymbol(kind) => format!("\"{}\"", kind),
            AstNode::CharacterLiteral(c) => format!("'{}'", c),
            AstNode::OpAdd { .. } => "+".to_string(),
            AstNode::OpConcat { .. } => "&".to_string(),
            AstNode::OpExpon { .. } => "**".to_string(),
            AstNode::OpSubtract { .. } => "-".to_string(),
            AstNode::OpDivide { .. } => "/".to_string(),
            AstNode::OpMod { .. } => "mod".to_string(),
            AstNode::OpMultiply { .. } => "*".to_string(),
            AstNode::OpRem { .. } => "rem".to_string(),
            AstNode::OpAnd { .. } => "and".to_string(),
            AstNode::OpEq { .. } => "=".to_string(),
            AstNode::OpGe { .. } => ">=".to_string(),
            AstNode::OpGt { .. } => ">".to_string(),
            AstNode::OpLe { .. } => "<=".to_string(),
            AstNode::OpLt { .. } => "<".to_string(),
            AstNode::OpNe { .. } => "/=".to_string(),
            AstNode::OpOr { .. } => "or".to_string(),
            AstNode::OpXor { .. } => "xor".to_string(),
            AstNode::OpRotateLeft => "<<rotate".to_string(),
            AstNode::OpRotateRight => ">>rotate".to_string(),
            AstNode::OpShiftLeft => "<<shift".to_string(),
            AstNode::OpShiftRight => ">>shift".to_string(),
            AstNode::OpShiftRightArithmetic => ">>shift_arithmetic".to_string(),
            AstNode::OpAbs { .. } => "abs".to_string(),
            AstNode::OpMinus { .. } => "-".to_string(),
            AstNode::OpNot { .. } => "not".to_string(),
            AstNode::OpPlus { .. } => "+".to_string(),
            _ => unreachable!("不支持其他类型到名称的转换"),
        }
    }
}

impl AstNode {
    #[inline]

    /// Returns all child NodeIds for tree traversal.
    pub fn child_ids(&self) -> Vec<NodeId> {
        match self {
            Self::UnusedAtStart
            | Self::Empty
            | Self::Error
            | Self::ExpandedName
            | Self::Identifier(_)
            | Self::OperatorSymbol(_)
            | Self::CharacterLiteral(_)
            | Self::IntegerLiteral(_)
            | Self::RealLiteral(_)
            | Self::StringLiteral(_)
            | Self::Null
            | Self::Reference
            | Self::SubprogramInfo
            | Self::TypeConversion
            | Self::UncheckedExpression
            | Self::UncheckedTypeConversion
            | Self::RaiseConstraintError
            | Self::RaiseProgramError
            | Self::RaiseStorageError
            | Self::FreezeEntity
            | Self::CompilationUnitAux
            | Self::ImplicitLabelDeclaration
            | Self::EntryCallStatement
            | Self::FreeStatement
            | Self::NullStatement
            | Self::OthersChoice
            | Self::ItypeReference
            | Self::FormalDecimalFixedPointDefinition
            | Self::FormalDiscreteTypeDefinition
            | Self::FormalFloatingPointDefinition
            | Self::FormalModularTypeDefinition
            | Self::FormalOrdinaryFixedPointDefinition
            | Self::FormalSignedIntegerTypeDefinition
            | Self::FormalPrivateTypeDefinition { .. }
            | Self::ValidateUncheckedConversion
            | Self::WithTypeClause
            | Self::UnusedAtEnd
            | Self::DefiningCharacterLiteral(_)
            | Self::DefiningIdentifier(_)
            | Self::DefiningOperatorSymbol(_)
            | Self::OpRotateLeft
            | Self::OpRotateRight
            | Self::OpShiftLeft
            | Self::OpShiftRight
            | Self::OpShiftRightArithmetic
            | Self::ConditionalExpression
            | Self::ExceptionDeclaration { .. }
            | Self::NumberDeclaration { .. } => Vec::new(),

            // Representation clauses
            Self::AtClause { identifier, expression } => vec![*identifier, *expression],
            Self::ComponentClause {
                component_name,
                position,
                first_bit,
                last_bit,
            } => {
                vec![*component_name, *position, *first_bit, *last_bit]
            }
            Self::EnumerationRepresentationClause {
                identifier,
                array_aggregate,
            } => {
                vec![*identifier, *array_aggregate]
            }
            Self::ModClause { expression } => vec![*expression],
            Self::RecordRepresentationClause {
                identifier,
                mod_clause,
                component_clauses,
            } => {
                let mut v = vec![*identifier, *mod_clause];
                v.extend(component_clauses);
                v
            }
            Self::AttributeDefinitionClause { name, expression, .. } => vec![*name, *expression],
            Self::Pragma {
                argument_associations, ..
            } => argument_associations.clone(),
            Self::PragmaArgumentAssociation { expression, .. } => vec![*expression],

            // Binary ops
            Self::OpAdd { left_opnd, right_opnd }
            | Self::OpConcat { left_opnd, right_opnd }
            | Self::OpExpon { left_opnd, right_opnd }
            | Self::OpSubtract { left_opnd, right_opnd }
            | Self::OpDivide { left_opnd, right_opnd }
            | Self::OpMod { left_opnd, right_opnd }
            | Self::OpMultiply { left_opnd, right_opnd }
            | Self::OpRem { left_opnd, right_opnd }
            | Self::OpAnd { left_opnd, right_opnd }
            | Self::OpEq { left_opnd, right_opnd }
            | Self::OpGe { left_opnd, right_opnd }
            | Self::OpGt { left_opnd, right_opnd }
            | Self::OpLe { left_opnd, right_opnd }
            | Self::OpLt { left_opnd, right_opnd }
            | Self::OpNe { left_opnd, right_opnd }
            | Self::OpOr { left_opnd, right_opnd }
            | Self::OpXor { left_opnd, right_opnd }
            | Self::AndThen { left_opnd, right_opnd }
            | Self::OrElse { left_opnd, right_opnd }
            | Self::In { left_opnd, right_opnd }
            | Self::NotIn { left_opnd, right_opnd } => vec![*left_opnd, *right_opnd],

            // Unary ops
            Self::OpAbs { right_opnd }
            | Self::OpMinus { right_opnd }
            | Self::OpNot { right_opnd }
            | Self::OpPlus { right_opnd } => vec![*right_opnd],

            // Expressions
            Self::AttributeReference { prefix, expression, .. } => vec![*prefix, *expression],
            Self::ExplicitDereference { prefix } => vec![*prefix],
            Self::FunctionCall {
                name,
                parameter_associations,
            } => {
                let mut v = vec![*name];
                v.extend(parameter_associations);
                v
            }
            Self::IndexedComponent { prefix, expressions } => {
                let mut v = vec![*prefix];
                v.extend(expressions);
                v
            }
            Self::ProcedureCallStatement {
                name,
                parameter_associations,
            } => {
                let mut v = vec![*name];
                v.extend(parameter_associations);
                v
            }
            Self::QualifiedExpression {
                subtype_mark,
                expression,
            } => vec![*subtype_mark, *expression],
            Self::Aggregate {
                expressions,
                component_associations,
                ..
            } => {
                let mut v = expressions.clone();
                v.extend(component_associations);
                v
            }
            Self::Allocator { expression } => vec![*expression],
            Self::ExtensionAggregate {
                ancestor_part,
                expressions,
                component_associations,
                ..
            } => {
                let mut v = vec![*ancestor_part];
                v.extend(expressions);
                v.extend(component_associations);
                v
            }
            Self::Range { low_bound, high_bound } => vec![*low_bound, *high_bound],
            Self::SelectedComponent { prefix, selector_name } => vec![*prefix, *selector_name],
            Self::Slice { prefix, discrete_range } => vec![*prefix, *discrete_range],
            Self::SubtypeIndication {
                subtype_mark,
                constraint,
            } => {
                let mut v = vec![*subtype_mark];
                if constraint.is_valid() {
                    v.push(*constraint);
                }
                v
            }

            // Declarations
            Self::ComponentDeclaration {
                defining_identifier,
                component_definition,
                expression,
            } => {
                vec![*defining_identifier, *component_definition, *expression]
            }
            Self::EntryDeclaration {
                defining_identifier,
                discrete_subtype_definition,
                parameter_specifications,
            } => {
                let mut v = vec![*defining_identifier, *discrete_subtype_definition];
                v.extend(parameter_specifications);
                v
            }
            Self::FormalObjectDeclaration {
                defining_identifier,
                subtype_mark,
                expression,
                ..
            } => {
                vec![*defining_identifier, *subtype_mark, *expression]
            }
            Self::FormalTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                formal_type_definition,
                ..
            } => {
                let mut v = vec![*defining_identifier, *formal_type_definition];
                v.extend(discriminant_specifications);
                v
            }
            Self::FullTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                type_definition,
            } => {
                let mut v = vec![*defining_identifier, *type_definition];
                v.extend(discriminant_specifications);
                v
            }
            Self::IncompleteTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                ..
            } => {
                let mut v = vec![*defining_identifier];
                v.extend(discriminant_specifications);
                v
            }
            Self::LoopParameterSpecification {
                defining_identifier,
                discrete_subtype_definition,
                ..
            } => {
                vec![*defining_identifier, *discrete_subtype_definition]
            }
            Self::ObjectDeclaration {
                defining_identifier,
                object_definition,
                expression,
                ..
            } => {
                vec![*defining_identifier, *object_definition, *expression]
            }
            Self::ProtectedTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                protected_definition,
            } => {
                let mut v = vec![*defining_identifier, *protected_definition];
                v.extend(discriminant_specifications);
                v
            }
            Self::PrivateExtensionDeclaration {
                defining_identifier,
                discriminant_specifications,
                subtype_indication,
                ..
            } => {
                let mut v = vec![*defining_identifier, *subtype_indication];
                v.extend(discriminant_specifications);
                v
            }
            Self::PrivateTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                ..
            } => {
                let mut v = vec![*defining_identifier];
                v.extend(discriminant_specifications);
                v
            }
            Self::SubtypeDeclaration {
                defining_identifier,
                subtype_indication,
            } => {
                vec![*defining_identifier, *subtype_indication]
            }
            Self::FunctionSpecification {
                defining_unit_name,
                parameter_specifications,
                subtype_mark,
            } => {
                let mut v = vec![*defining_unit_name, *subtype_mark];
                v.extend(parameter_specifications);
                v
            }
            Self::ProcedureSpecification {
                defining_unit_name,
                parameter_specifications,
            } => {
                let mut v = vec![*defining_unit_name];
                v.extend(parameter_specifications);
                v
            }
            Self::EntryIndexSpecification {
                defining_identifier,
                discrete_subtype_definition,
            } => {
                vec![*defining_identifier, *discrete_subtype_definition]
            }
            Self::AccessFunctionDefinition {
                parameter_specifications,
                subtype_mark,
                ..
            } => {
                let mut v = vec![*subtype_mark];
                v.extend(parameter_specifications);
                v
            }
            Self::AccessProcedureDefinition {
                parameter_specifications,
                ..
            } => parameter_specifications.clone(),
            Self::TaskTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                task_definition,
            } => {
                let mut v = vec![*defining_identifier, *task_definition];
                v.extend(discriminant_specifications);
                v
            }
            Self::PackageBodyStub { defining_identifier }
            | Self::ProtectedBodyStub { defining_identifier }
            | Self::TaskBodyStub { defining_identifier } => vec![*defining_identifier],
            Self::SubprogramBodyStub { specification } => vec![*specification],
            Self::FunctionInstantiation {
                defining_unit_name,
                name,
                generic_associations,
            }
            | Self::PackageInstantiation {
                defining_unit_name,
                name,
                generic_associations,
            }
            | Self::ProcedureInstantiation {
                defining_unit_name,
                name,
                generic_associations,
            } => {
                let mut v = vec![*defining_unit_name, *name];
                v.extend(generic_associations);
                v
            }
            Self::PackageBody {
                defining_unit_name,
                declarations,
                handled_statement_sequence,
                ..
            } => {
                let mut v = vec![*defining_unit_name, *handled_statement_sequence];
                v.extend(declarations);
                v
            }
            Self::SubprogramBody {
                specification,
                declarations,
                handled_statement_sequence,
                ..
            } => {
                let mut v = vec![*specification, *handled_statement_sequence];
                v.extend(declarations);
                v
            }
            Self::ProtectedBody {
                defining_identifier,
                declarations,
                ..
            } => {
                let mut v = vec![*defining_identifier];
                v.extend(declarations);
                v
            }
            Self::TaskBody {
                defining_identifier,
                declarations,
                handled_statement_sequence,
                ..
            } => {
                let mut v = vec![*defining_identifier, *handled_statement_sequence];
                v.extend(declarations);
                v
            }
            Self::PackageDeclaration { specification } => vec![*specification],
            Self::SingleTaskDeclaration {
                defining_identifier,
                task_definition,
            } => {
                vec![*defining_identifier, *task_definition]
            }
            Self::SubprogramDeclaration { specification } => vec![*specification],
            Self::UsePackageClause { names } => names.clone(),
            Self::GenericPackageDeclaration {
                specification,
                generic_formal_declarations,
            } => {
                let mut v = vec![*specification];
                v.extend(generic_formal_declarations);
                v
            }
            Self::GenericSubprogramDeclaration {
                specification,
                generic_formal_declarations,
            } => {
                let mut v = vec![*specification];
                v.extend(generic_formal_declarations);
                v
            }
            Self::ConstrainedArrayDefinition {
                discrete_subtype_definitions,
                component_definition,
            } => {
                let mut v = vec![*component_definition];
                v.extend(discrete_subtype_definitions);
                v
            }
            Self::UnconstrainedArrayDefinition {
                subtype_marks,
                component_definition,
            } => {
                let mut v = vec![*component_definition];
                v.extend(subtype_marks);
                v
            }
            Self::ExceptionRenamingDeclaration {
                defining_identifier,
                name,
            } => vec![*defining_identifier, *name],
            Self::ObjectRenamingDeclaration {
                defining_identifier,
                subtype_mark,
                name,
            } => {
                vec![*defining_identifier, *subtype_mark, *name]
            }
            Self::PackageRenamingDeclaration {
                defining_unit_name,
                name,
            } => vec![*defining_unit_name, *name],
            Self::SubprogramRenamingDeclaration { name, specification } => vec![*name, *specification],
            Self::GenericFunctionRenamingDeclaration {
                defining_unit_name,
                name,
            }
            | Self::GenericPackageRenamingDeclaration {
                defining_unit_name,
                name,
            }
            | Self::GenericProcedureRenamingDeclaration {
                defining_unit_name,
                name,
            } => vec![*defining_unit_name, *name],
            Self::AbortStatement { names } => names.clone(),
            Self::AcceptStatement {
                entry_direct_name,
                parameter_specifications,
                entry_index,
                handled_statement_sequence,
            } => {
                let mut v = vec![*entry_direct_name, *entry_index, *handled_statement_sequence];
                v.extend(parameter_specifications);
                v
            }
            Self::AssignmentStatement { name, expression } => vec![*name, *expression],
            Self::AsynchronousSelect {
                triggering_alternative,
                abortable_part,
            } => vec![*triggering_alternative, *abortable_part],
            Self::BlockStatement {
                identifier,
                declarations,
                handled_statement_sequence,
                ..
            } => {
                let mut v = vec![*identifier, *handled_statement_sequence];
                v.extend(declarations);
                v
            }
            Self::CaseStatement {
                expression,
                alternatives,
            } => {
                let mut v = vec![*expression];
                v.extend(alternatives);
                v
            }
            Self::CodeStatement { expression } => vec![*expression],
            Self::ConditionalEntryCall {
                entry_call_alternative,
                else_statements,
            } => {
                let mut v = vec![*entry_call_alternative];
                v.extend(else_statements);
                v
            }
            Self::DelayRelativeStatement { expression } | Self::DelayUntilStatement { expression } => vec![*expression],
            Self::GotoStatement { name } => vec![*name],
            Self::LoopStatement {
                identifier,
                iteration_scheme,
                statements,
                ..
            } => {
                let mut v = vec![*identifier, *iteration_scheme];
                v.extend(statements);
                v
            }
            Self::RaiseStatement { name } => vec![*name],
            Self::RequeueStatement { name, .. } => vec![*name],
            Self::ReturnStatement { expression } => vec![*expression],
            Self::SelectiveAccept {
                selective_alternatives,
                else_statements,
            } => {
                let mut v = selective_alternatives.clone();
                v.extend(else_statements);
                v
            }
            Self::TimedEntryCall {
                entry_call_alternative,
                delay_alternative,
            } => {
                vec![*entry_call_alternative, *delay_alternative]
            }
            Self::ExitStatement { name, condition } => vec![*name, *condition],
            Self::IfStatement {
                condition,
                then_statements,
                elsif_parts,
                else_statements,
            } => {
                let mut v = vec![*condition];
                v.extend(then_statements);
                v.extend(elsif_parts);
                v.extend(else_statements);
                v
            }
            Self::AcceptAlternative {
                accept_statement,
                statements,
                condition,
            } => {
                let mut v = vec![*accept_statement, *condition];
                v.extend(statements);
                v
            }
            Self::DelayAlternative {
                delay_statement,
                statements,
                condition,
            } => {
                let mut v = vec![*delay_statement, *condition];
                v.extend(statements);
                v
            }
            Self::ElsifPart {
                condition,
                then_statements,
            } => {
                let mut v = vec![*condition];
                v.extend(then_statements);
                v
            }
            Self::EntryBodyFormalPart {
                entry_index_specification,
                parameter_specifications,
                condition,
            } => {
                let mut v = vec![*entry_index_specification, *condition];
                v.extend(parameter_specifications);
                v
            }
            Self::IterationScheme {
                condition,
                loop_parameter_specification,
            } => {
                vec![*condition, *loop_parameter_specification]
            }
            Self::TerminateAlternative { condition } => vec![*condition],
            Self::AbortablePart { statements } => statements.clone(),
            Self::AbstractSubprogramDeclaration { specification } => vec![*specification],
            Self::AccessDefinition { subtype_mark } => vec![*subtype_mark],
            Self::AccessToObjectDefinition { subtype_indication, .. } => vec![*subtype_indication],
            Self::CaseStatementAlternative {
                discrete_choices,
                statements,
            } => {
                let mut v = discrete_choices.clone();
                v.extend(statements);
                v
            }
            Self::CompilationUnit {
                context_items,
                unit,
                aux_decls_node,
                ..
            } => {
                let mut v = context_items.clone();
                v.push(*unit);
                if aux_decls_node.is_valid() {
                    v.push(*aux_decls_node);
                }
                v
            }
            Self::ComponentAssociation { choices, expression } => {
                let mut v = choices.clone();
                v.push(*expression);
                v
            }
            Self::ComponentDefinition { subtype_indication, .. } => vec![*subtype_indication],
            Self::ComponentList {
                component_items,
                variant_part,
                ..
            } => {
                let mut v = component_items.clone();
                if variant_part.is_valid() {
                    v.push(*variant_part);
                }
                v
            }
            Self::DerivedTypeDefinition {
                subtype_indication,
                record_extension_part,
                ..
            } => {
                let mut v = vec![*subtype_indication];
                if record_extension_part.is_valid() {
                    v.push(*record_extension_part);
                }
                v
            }
            Self::DecimalFixedPointDefinition {
                delta_expression,
                digits_expression,
                real_range_specification,
            } => {
                vec![*delta_expression, *digits_expression, *real_range_specification]
            }
            Self::DefiningProgramUnitName {
                name,
                defining_identifier,
            } => vec![*name, *defining_identifier],
            Self::DeltaConstraint {
                delta_expression,
                range_constraint,
            } => vec![*delta_expression, *range_constraint],
            Self::Designator { name, identifier } => vec![*name, *identifier],
            Self::DigitsConstraint {
                digits_expression,
                range_constraint,
            } => vec![*digits_expression, *range_constraint],
            Self::DiscriminantAssociation {
                selector_names,
                expression,
            } => {
                let mut v = selector_names.clone();
                v.push(*expression);
                v
            }
            Self::DiscriminantSpecification {
                defining_identifier,
                discriminant_type,
                expression,
            } => {
                vec![*defining_identifier, *discriminant_type, *expression]
            }
            Self::EnumerationTypeDefinition { literals } => literals.clone(),
            Self::EntryBody {
                defining_identifier,
                entry_body_formal_part,
                condition,
                declarations,
                handled_statement_sequence,
                ..
            } => {
                let mut v = vec![
                    *defining_identifier,
                    *entry_body_formal_part,
                    *condition,
                    *handled_statement_sequence,
                ];
                v.extend(declarations);
                v
            }
            Self::EntryCallAlternative {
                entry_call_statement,
                statements,
            } => {
                let mut v = vec![*entry_call_statement];
                v.extend(statements);
                v
            }
            Self::ExceptionHandler {
                exception_choices,
                choice_parameter,
                statements,
            } => {
                let mut v = exception_choices.clone();
                if choice_parameter.is_valid() {
                    v.push(*choice_parameter);
                }
                v.extend(statements);
                v
            }
            Self::FloatingPointDefinition {
                digits_expression,
                real_range_specification,
            } => {
                vec![*digits_expression, *real_range_specification]
            }
            Self::FormalSubprogramDeclaration {
                specification,
                default_name,
                ..
            } => {
                let mut v = vec![*specification];
                if default_name.is_valid() {
                    v.push(*default_name);
                }
                v
            }
            Self::FormalDerivedTypeDefinition { subtype_mark, .. } => vec![*subtype_mark],
            Self::FormalPackageDeclaration {
                defining_identifier,
                name,
                generic_associations,
                ..
            } => {
                let mut v = vec![*defining_identifier, *name];
                v.extend(generic_associations);
                v
            }
            Self::GenericAssociation {
                selector_name,
                explicit_generic_actual_parameter,
            } => {
                vec![*selector_name, *explicit_generic_actual_parameter]
            }
            Self::HandledSequenceOfStatements {
                statements,
                exception_handlers,
            } => {
                let mut v = statements.clone();
                v.extend(exception_handlers);
                v
            }
            Self::IndexOrDiscriminantConstraint { constraints } => constraints.clone(),
            Self::Label { identifier } => vec![*identifier],
            Self::ModularTypeDefinition { expression } => vec![*expression],
            Self::NumberDeclaration {
                defining_identifier,
                expression,
            } => vec![*defining_identifier, *expression],
            Self::OrdinaryFixedPointDefinition {
                delta_expression,
                real_range_specification,
            } => {
                vec![*delta_expression, *real_range_specification]
            }
            Self::PackageSpecification {
                defining_unit_name,
                visible_declarations,
                private_declarations,
            } => {
                let mut v = vec![*defining_unit_name];
                v.extend(visible_declarations);
                v.extend(private_declarations);
                v
            }
            Self::ParameterAssociation {
                selector_name,
                explicit_actual_parameter,
            } => {
                vec![*selector_name, *explicit_actual_parameter]
            }
            Self::ParameterSpecification {
                defining_identifier,
                parameter_type,
                expression,
                ..
            } => {
                vec![*defining_identifier, *parameter_type, *expression]
            }
            Self::ProtectedDefinition {
                visible_declarations,
                private_declarations,
            } => {
                let mut v = visible_declarations.clone();
                v.extend(private_declarations);
                v
            }
            Self::RangeConstraint { range_expression } => vec![*range_expression],
            Self::RealRangeSpecification { low_bound, high_bound } => vec![*low_bound, *high_bound],
            Self::RecordDefinition { component_list, .. } => vec![*component_list],
            Self::SignedIntegerTypeDefinition { low_bound, high_bound } => vec![*low_bound, *high_bound],
            Self::SingleProtectedDeclaration {
                defining_identifier,
                protected_definition,
            } => {
                vec![*defining_identifier, *protected_definition]
            }
            Self::Subunit { name, proper_body } => vec![*name, *proper_body],
            Self::TaskDefinition {
                visible_declarations,
                private_declarations,
            } => {
                let mut v = visible_declarations.clone();
                v.extend(private_declarations);
                v
            }
            Self::TriggeringAlternative {
                triggering_statement,
                statements,
            } => {
                let mut v = vec![*triggering_statement];
                v.extend(statements);
                v
            }
            Self::UseTypeClause { subtype_marks } => subtype_marks.clone(),
            Self::Variant {
                discrete_choices,
                component_list,
            } => {
                let mut v = discrete_choices.clone();
                v.push(*component_list);
                v
            }
            Self::VariantPart { name, variants } => {
                let mut v = vec![*name];
                v.extend(variants);
                v
            }
            Self::WithClause { name } => vec![*name],
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, AstNode::Empty)
    }
    #[inline]
    pub fn is_binary_op(&self) -> bool {
        BINARY_OP.contains(&self.kind())
    }
    #[inline]
    pub fn is_has_chars(&self) -> bool {
        HAS_CHARS.contains(&self.kind())
    }
    #[inline]
    pub fn is_body_stub(&self) -> bool {
        BODY_STUB.contains(&self.kind())
    }
    #[inline]
    pub fn is_has_condition(&self) -> bool {
        HAS_CONDITION.contains(&self.kind())
    }
}

impl AstNode {
    pub fn set_condition(&mut self, cond: NodeId) {
        match self {
            Self::ExitStatement { condition, .. }
            | Self::IfStatement { condition, .. }
            | Self::AcceptAlternative { condition, .. }
            | Self::DelayAlternative { condition, .. }
            | Self::ElsifPart { condition, .. }
            | Self::EntryBodyFormalPart { condition, .. }
            | Self::IterationScheme { condition, .. }
            | Self::TerminateAlternative { condition, .. } => {
                *condition = cond;
            }
            _ => unreachable!("不允许修改其他类型的AstNode"),
        }
    }
}

impl Default for &AstNode {
    fn default() -> Self {
        &AstNode::Empty
    }
}

impl AstNodeKind {
    #[inline]
    pub fn is_empty(&self) -> bool {
        matches!(self, AstNodeKind::Empty)
    }
    #[inline]
    pub fn is_binary_op(&self) -> bool {
        BINARY_OP.contains(self)
    }
    #[inline]
    pub fn is_has_chars(&self) -> bool {
        HAS_CHARS.contains(self)
    }
    #[inline]
    pub fn is_body_stub(&self) -> bool {
        BODY_STUB.contains(self)
    }
}

impl std::fmt::Display for AstNodeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

const BINARY_OP: RangeInclusive<AstNodeKind> = AstNodeKind::OpAdd..=AstNodeKind::OpShiftRightArithmetic;
const HAS_CHARS: RangeInclusive<AstNodeKind> = AstNodeKind::AttributeDefinitionClause..=AstNodeKind::OpPlus;
const BODY_STUB: RangeInclusive<AstNodeKind> = AstNodeKind::PackageBodyStub..=AstNodeKind::TaskBodyStub;
const HAS_CONDITION: RangeInclusive<AstNodeKind> = AstNodeKind::ExitStatement..=AstNodeKind::TerminateAlternative;

#[derive(Clone, Debug)]
pub struct AstNodeMetadata {
    pub(crate) sloc: usize,
    pub(crate) eloc: usize,
    pub(crate) parent_count: usize,
    pub(crate) end_label: NodeId,
    pub(crate) comes_from_source: bool,
    pub(crate) pragmas_before: Vec<NodeId>, // 紧邻该 node 之前出现的 pragma（解析该 node 前由 TriviaCollector 收集）
    pub(crate) pragmas_after: Vec<NodeId>,  // 紧邻该 node 之后出现的 pragma（同行或 scope 关闭前）
    /// 该 node 之前出现的独立行注释。
    ///
    /// 在 parser 消费到下一个有意义 token 之前，由 TriviaCollector 从 token 流中截获并挂载到
    /// 下一个被创建的 AST 节点上。
    pub(crate) leading_comments: Vec<String>,
    /// 该 node 同一行尾部出现的注释（`-- comment` 形式）。
    ///
    /// 判定依据：注释 token 与上一个 meaningful token 处于同一源代码行。
    /// 对应 Ada 中位于语句/声明末尾的行内注释。
    pub(crate) trailing_inline: Option<String>,
    /// 该 node 作用域闭合前、无后续节点认领的注释块。
    ///
    /// 当 parser 遇到 `end`、`end if`、`end loop` 等闭合标记时，
    /// 若 TriviaCollector 中仍有未认领的前置注释，则归入当前作用域节点的此字段。
    /// 对非作用域节点始终为空。
    pub(crate) trailing_block: Vec<String>,
}

impl AstNodeMetadata {
    pub fn leading_comments(&self) -> &[String] {
        &self.leading_comments
    }
    pub fn trailing_inline(&self) -> Option<&str> {
        self.trailing_inline.as_deref()
    }
    pub fn trailing_block(&self) -> &[String] {
        &self.trailing_block
    }
}

impl Default for AstNodeMetadata {
    fn default() -> Self {
        AstNodeMetadata {
            sloc: NO_LOC,
            eloc: NO_LOC,
            parent_count: 0,
            end_label: NodeId::EMPTY,
            comes_from_source: true,
            pragmas_before: Vec::new(),
            pragmas_after: Vec::new(),
            leading_comments: Vec::new(),
            trailing_inline: None,
            trailing_block: Vec::new(),
        }
    }
}

impl Parser {
    pub fn dump_node(&self, node: NodeId) {
        self.dump_node_to(&mut std::io::stdout(), node);
    }

    pub fn dump_node_to(&self, writer: &mut impl Write, node: NodeId) {
        self.dump_node_impl(writer, node, 0);
    }

    pub fn dump_node_to_string(&self, node: NodeId) -> String {
        let mut buf = Vec::new();
        self.dump_node_to(&mut buf, node);
        String::from_utf8(buf).unwrap_or_default()
    }

    fn dump_node_impl(&self, writer: &mut impl Write, node: NodeId, indent: usize) {
        let indent_str = "  ".repeat(indent);

        let ast_node = match self.get_node(node) {
            Some(node) => node,
            None => {
                if node.is_empty() {
                    writeln!(writer, "{}AstNode::EMPTY", indent_str).unwrap();
                } else if node.is_error() {
                    writeln!(writer, "{}AstNode::ERROR", indent_str).unwrap();
                } else {
                    writeln!(writer, "{}Error NodeId: {:?}", indent_str, node).unwrap();
                }
                return;
            }
        };

        // 输出 metadata 中的注释信息（调试用）
        if let Some(meta) = self.node_table.get_metadata(node) {
            if !meta.leading_comments.is_empty() {
                let _ = writeln!(writer, "{}  leading: {:?}", indent_str, meta.leading_comments);
            }
            if let Some(ref c) = meta.trailing_inline {
                let _ = writeln!(writer, "{}  trailing_inline: {:?}", indent_str, c);
            }
            if !meta.trailing_block.is_empty() {
                let _ = writeln!(writer, "{}  trailing_block: {:?}", indent_str, meta.trailing_block);
            }
        }

        match ast_node {
            AstNode::UnusedAtStart => writeln!(writer, "{}UnusedAtStart", indent_str).unwrap(),
            AstNode::AtClause { identifier, expression } => {
                writeln!(writer, "{}AtClause {{", indent_str).unwrap();
                writeln!(writer, "{}  identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *identifier, indent + 2);
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ComponentClause {
                component_name,
                position,
                first_bit,
                last_bit,
            } => {
                writeln!(writer, "{}ComponentClause {{", indent_str).unwrap();
                writeln!(writer, "{}  component_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *component_name, indent + 2);
                writeln!(writer, "{}  position:", indent_str).unwrap();
                self.dump_node_impl(writer, *position, indent + 2);
                writeln!(writer, "{}  first_bit:", indent_str).unwrap();
                self.dump_node_impl(writer, *first_bit, indent + 2);
                writeln!(writer, "{}  last_bit:", indent_str).unwrap();
                self.dump_node_impl(writer, *last_bit, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::EnumerationRepresentationClause {
                identifier,
                array_aggregate,
            } => {
                writeln!(writer, "{}EnumerationRepresentationClause {{", indent_str).unwrap();
                writeln!(writer, "{}  identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *identifier, indent + 2);
                writeln!(writer, "{}  array_aggregate:", indent_str).unwrap();
                self.dump_node_impl(writer, *array_aggregate, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ModClause { expression } => {
                writeln!(writer, "{}ModClause {{", indent_str).unwrap();
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::RecordRepresentationClause {
                identifier,
                mod_clause,
                component_clauses,
            } => {
                writeln!(writer, "{}RecordRepresentationClause {{", indent_str).unwrap();
                writeln!(writer, "{}  identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *identifier, indent + 2);
                if !mod_clause.is_empty() {
                    writeln!(writer, "{}  mod_clause:", indent_str).unwrap();
                    self.dump_node_impl(writer, *mod_clause, indent + 2);
                }
                if !component_clauses.is_empty() {
                    writeln!(writer, "{}  component_clauses: [", indent_str).unwrap();
                    for clause in component_clauses {
                        self.dump_node_impl(writer, *clause, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::AttributeDefinitionClause {
                name,
                expression,
                chars,
            } => {
                writeln!(writer, "{}AttributeDefinitionClause {{", indent_str).unwrap();
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}  chars: {:?}", indent_str, chars).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::Empty => writeln!(writer, "{}Empty", indent_str).unwrap(),
            AstNode::Pragma {
                name,
                argument_associations,
            } => {
                writeln!(writer, "{}Pragma {{", indent_str).unwrap();
                writeln!(writer, "{}  name: {:?}", indent_str, name).unwrap();
                if !argument_associations.is_empty() {
                    writeln!(writer, "{}  argument_associations: [", indent_str).unwrap();
                    for assoc in argument_associations {
                        self.dump_node_impl(writer, *assoc, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::PragmaArgumentAssociation { ident, expression } => {
                writeln!(writer, "{}PragmaArgumentAssociation {{", indent_str).unwrap();
                writeln!(writer, "{}  ident: {:?}", indent_str, ident).unwrap();
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::Error => writeln!(writer, "{}Error", indent_str).unwrap(),
            AstNode::DefiningCharacterLiteral(c) => {
                writeln!(writer, "{}DefiningCharacterLiteral('{}')", indent_str, c).unwrap()
            }
            AstNode::DefiningIdentifier(name) => {
                writeln!(writer, "{}DefiningIdentifier({})", indent_str, name).unwrap()
            }
            AstNode::DefiningOperatorSymbol(op_kind) => {
                writeln!(writer, "{}DefiningOperatorSymbol({:?})", indent_str, op_kind).unwrap()
            }
            AstNode::ExpandedName => writeln!(writer, "{}ExpandedName", indent_str).unwrap(),
            AstNode::Identifier(name) => writeln!(writer, "{}Identifier({})", indent_str, name).unwrap(),
            AstNode::OperatorSymbol(op_kind) => {
                writeln!(writer, "{}OperatorSymbol({:?})", indent_str, op_kind).unwrap()
            }
            AstNode::CharacterLiteral(c) => writeln!(writer, "{}CharacterLiteral('{}')", indent_str, c).unwrap(),
            AstNode::OpAdd { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpAdd {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpConcat { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpConcat {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpExpon { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpExpon {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpSubtract { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpSubtract {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpDivide { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpDivide {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpMod { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpMod {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpMultiply { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpMultiply {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpRem { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpRem {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpAnd { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpAnd {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpEq { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpEq {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpGe { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpGe {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpGt { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpGt {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpLe { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpLe {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpLt { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpLt {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpNe { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpNe {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpOr { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpOr {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpXor { left_opnd, right_opnd } => {
                writeln!(writer, "{}OpXor {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpRotateLeft => writeln!(writer, "{}OpRotateLeft", indent_str).unwrap(),
            AstNode::OpRotateRight => writeln!(writer, "{}OpRotateRight", indent_str).unwrap(),
            AstNode::OpShiftLeft => writeln!(writer, "{}OpShiftLeft", indent_str).unwrap(),
            AstNode::OpShiftRight => writeln!(writer, "{}OpShiftRight", indent_str).unwrap(),
            AstNode::OpShiftRightArithmetic => writeln!(writer, "{}OpShiftRightArithmetic", indent_str).unwrap(),
            AstNode::OpAbs { right_opnd } => {
                writeln!(writer, "{}OpAbs {{", indent_str).unwrap();
                writeln!(writer, "{}  operand:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpMinus { right_opnd } => {
                writeln!(writer, "{}OpMinus {{", indent_str).unwrap();
                writeln!(writer, "{}  operand:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpNot { right_opnd } => {
                writeln!(writer, "{}OpNot {{", indent_str).unwrap();
                writeln!(writer, "{}  operand:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OpPlus { right_opnd } => {
                writeln!(writer, "{}OpPlus {{", indent_str).unwrap();
                writeln!(writer, "{}  operand:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::AttributeReference {
                prefix,
                attribute_name,
                expression,
            } => {
                writeln!(writer, "{}AttributeReference {{", indent_str).unwrap();
                writeln!(writer, "{}  prefix:", indent_str).unwrap();
                self.dump_node_impl(writer, *prefix, indent + 2);
                writeln!(writer, "{}  attribute_name: {:?}", indent_str, attribute_name).unwrap();
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::AndThen { left_opnd, right_opnd } => {
                writeln!(writer, "{}AndThen {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ConditionalExpression => writeln!(writer, "{}ConditionalExpression", indent_str).unwrap(),
            AstNode::ExplicitDereference { prefix } => {
                writeln!(writer, "{}ExplicitDereference {{", indent_str).unwrap();
                writeln!(writer, "{}  prefix:", indent_str).unwrap();
                self.dump_node_impl(writer, *prefix, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::FunctionCall {
                name,
                parameter_associations,
            } => {
                writeln!(writer, "{}FunctionCall {{", indent_str).unwrap();
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                if !parameter_associations.is_empty() {
                    writeln!(writer, "{}  parameter_associations: [", indent_str).unwrap();
                    for param in parameter_associations {
                        self.dump_node_impl(writer, *param, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::In { left_opnd, right_opnd } => {
                writeln!(writer, "{}In {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::IndexedComponent { prefix, expressions } => {
                writeln!(writer, "{}IndexedComponent {{", indent_str).unwrap();
                writeln!(writer, "{}  prefix:", indent_str).unwrap();
                self.dump_node_impl(writer, *prefix, indent + 2);
                if !expressions.is_empty() {
                    writeln!(writer, "{}  expressions: [", indent_str).unwrap();
                    for expr in expressions {
                        self.dump_node_impl(writer, *expr, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::IntegerLiteral(val) => writeln!(writer, "{}IntegerLiteral({})", indent_str, val).unwrap(),
            AstNode::NotIn { left_opnd, right_opnd } => {
                writeln!(writer, "{}NotIn {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::Null => writeln!(writer, "{}Null", indent_str).unwrap(),
            AstNode::OrElse { left_opnd, right_opnd } => {
                writeln!(writer, "{}OrElse {{", indent_str).unwrap();
                writeln!(writer, "{}  left:", indent_str).unwrap();
                self.dump_node_impl(writer, *left_opnd, indent + 2);
                writeln!(writer, "{}  right:", indent_str).unwrap();
                self.dump_node_impl(writer, *right_opnd, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ProcedureCallStatement {
                name,
                parameter_associations,
            } => {
                writeln!(writer, "{}ProcedureCallStatement {{", indent_str).unwrap();
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                if !parameter_associations.is_empty() {
                    writeln!(writer, "{}  parameter_associations: [", indent_str).unwrap();
                    for param in parameter_associations {
                        self.dump_node_impl(writer, *param, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::QualifiedExpression {
                subtype_mark,
                expression,
            } => {
                writeln!(writer, "{}QualifiedExpression {{", indent_str).unwrap();
                writeln!(writer, "{}  subtype_mark:", indent_str).unwrap();
                self.dump_node_impl(writer, *subtype_mark, indent + 2);
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::RaiseConstraintError => writeln!(writer, "{}RaiseConstraintError", indent_str).unwrap(),
            AstNode::RaiseProgramError => writeln!(writer, "{}RaiseProgramError", indent_str).unwrap(),
            AstNode::RaiseStorageError => writeln!(writer, "{}RaiseStorageError", indent_str).unwrap(),
            AstNode::Aggregate {
                expressions,
                component_associations,
                null_record_present,
            } => {
                writeln!(writer, "{}Aggregate {{", indent_str).unwrap();
                if !expressions.is_empty() {
                    writeln!(writer, "{}  expressions: [", indent_str).unwrap();
                    for expr in expressions {
                        self.dump_node_impl(writer, *expr, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !component_associations.is_empty() {
                    writeln!(writer, "{}  component_associations: [", indent_str).unwrap();
                    for assoc in component_associations {
                        self.dump_node_impl(writer, *assoc, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  null_record_present: {}", indent_str, null_record_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::Allocator { expression } => {
                writeln!(writer, "{}Allocator {{", indent_str).unwrap();
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ExtensionAggregate {
                ancestor_part,
                expressions,
                component_associations,
                null_record_present,
            } => {
                writeln!(writer, "{}ExtensionAggregate {{", indent_str).unwrap();
                writeln!(writer, "{}  ancestor_part:", indent_str).unwrap();
                self.dump_node_impl(writer, *ancestor_part, indent + 2);
                if !expressions.is_empty() {
                    writeln!(writer, "{}  expressions: [", indent_str).unwrap();
                    for expr in expressions {
                        self.dump_node_impl(writer, *expr, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !component_associations.is_empty() {
                    writeln!(writer, "{}  component_associations: [", indent_str).unwrap();
                    for assoc in component_associations {
                        self.dump_node_impl(writer, *assoc, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  null_record_present: {}", indent_str, null_record_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::Range { low_bound, high_bound } => {
                writeln!(writer, "{}Range {{", indent_str).unwrap();
                writeln!(writer, "{}  low_bound:", indent_str).unwrap();
                self.dump_node_impl(writer, *low_bound, indent + 2);
                writeln!(writer, "{}  high_bound:", indent_str).unwrap();
                self.dump_node_impl(writer, *high_bound, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::RealLiteral(val) => writeln!(writer, "{}RealLiteral({})", indent_str, val).unwrap(),
            AstNode::Reference => writeln!(writer, "{}Reference", indent_str).unwrap(),
            AstNode::SelectedComponent { prefix, selector_name } => {
                writeln!(writer, "{}SelectedComponent {{", indent_str).unwrap();
                writeln!(writer, "{}  prefix:", indent_str).unwrap();
                self.dump_node_impl(writer, *prefix, indent + 2);
                writeln!(writer, "{}  selector_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *selector_name, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::Slice { prefix, discrete_range } => {
                writeln!(writer, "{}Slice {{", indent_str).unwrap();
                writeln!(writer, "{}  prefix:", indent_str).unwrap();
                self.dump_node_impl(writer, *prefix, indent + 2);
                writeln!(writer, "{}  discrete_range:", indent_str).unwrap();
                self.dump_node_impl(writer, *discrete_range, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::StringLiteral(val) => writeln!(writer, "{}StringLiteral({})", indent_str, val).unwrap(),
            AstNode::SubprogramInfo => writeln!(writer, "{}SubprogramInfo", indent_str).unwrap(),
            AstNode::TypeConversion => writeln!(writer, "{}TypeConversion", indent_str).unwrap(),
            AstNode::UncheckedExpression => writeln!(writer, "{}UncheckedExpression", indent_str).unwrap(),
            AstNode::UncheckedTypeConversion => writeln!(writer, "{}UncheckedTypeConversion", indent_str).unwrap(),
            AstNode::SubtypeIndication {
                subtype_mark,
                constraint,
            } => {
                writeln!(writer, "{}SubtypeIndication {{", indent_str).unwrap();
                writeln!(writer, "{}  subtype_mark:", indent_str).unwrap();
                self.dump_node_impl(writer, *subtype_mark, indent + 2);
                if !constraint.is_empty() {
                    writeln!(writer, "{}  constraint:", indent_str).unwrap();
                    self.dump_node_impl(writer, *constraint, indent + 2);
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ComponentDeclaration {
                defining_identifier,
                component_definition,
                expression,
            } => {
                writeln!(writer, "{}ComponentDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  component_definition:", indent_str).unwrap();
                self.dump_node_impl(writer, *component_definition, indent + 2);
                if !expression.is_empty() {
                    writeln!(writer, "{}  expression:", indent_str).unwrap();
                    self.dump_node_impl(writer, *expression, indent + 2);
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::EntryDeclaration {
                defining_identifier,
                discrete_subtype_definition,
                parameter_specifications,
            } => {
                writeln!(writer, "{}EntryDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                if !discrete_subtype_definition.is_empty() {
                    writeln!(writer, "{}  discrete_subtype_definition:", indent_str).unwrap();
                    self.dump_node_impl(writer, *discrete_subtype_definition, indent + 2);
                }
                if !parameter_specifications.is_empty() {
                    writeln!(writer, "{}  parameter_specifications: [", indent_str).unwrap();
                    for param in parameter_specifications {
                        self.dump_node_impl(writer, *param, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::FormalObjectDeclaration {
                defining_identifier,
                mode,
                subtype_mark,
                expression,
            } => {
                writeln!(writer, "{}FormalObjectDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  mode: {:?}", indent_str, mode).unwrap();
                writeln!(writer, "{}  subtype_mark:", indent_str).unwrap();
                self.dump_node_impl(writer, *subtype_mark, indent + 2);
                if !expression.is_empty() {
                    writeln!(writer, "{}  expression:", indent_str).unwrap();
                    self.dump_node_impl(writer, *expression, indent + 2);
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::FormalTypeDeclaration {
                defining_identifier,
                unknown_discriminants_present,
                discriminant_specifications,
                formal_type_definition,
            } => {
                writeln!(writer, "{}FormalTypeDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(
                    writer,
                    "{}  unknown_discriminants_present: {}",
                    indent_str, unknown_discriminants_present
                );
                if !discriminant_specifications.is_empty() {
                    writeln!(writer, "{}  discriminant_specifications: [", indent_str).unwrap();
                    for spec in discriminant_specifications {
                        self.dump_node_impl(writer, *spec, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  formal_type_definition:", indent_str).unwrap();
                self.dump_node_impl(writer, *formal_type_definition, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::FullTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                type_definition,
            } => {
                writeln!(writer, "{}FullTypeDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                if !discriminant_specifications.is_empty() {
                    writeln!(writer, "{}  discriminant_specifications: [", indent_str).unwrap();
                    for spec in discriminant_specifications {
                        self.dump_node_impl(writer, *spec, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  type_definition:", indent_str).unwrap();
                self.dump_node_impl(writer, *type_definition, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::IncompleteTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                unknown_discriminants_present,
            } => {
                writeln!(writer, "{}IncompleteTypeDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                if !discriminant_specifications.is_empty() {
                    writeln!(writer, "{}  discriminant_specifications: [", indent_str).unwrap();
                    for spec in discriminant_specifications {
                        self.dump_node_impl(writer, *spec, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(
                    writer,
                    "{}  unknown_discriminants_present: {}",
                    indent_str, unknown_discriminants_present
                );
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::LoopParameterSpecification {
                defining_identifier,
                discrete_subtype_definition,
                reverse_present,
            } => {
                writeln!(writer, "{}LoopParameterSpecification {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  discrete_subtype_definition:", indent_str).unwrap();
                self.dump_node_impl(writer, *discrete_subtype_definition, indent + 2);
                writeln!(writer, "{}  reverse_present: {}", indent_str, reverse_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ObjectDeclaration {
                defining_identifier,
                object_definition,
                expression,
                aliased_present,
                constant_present,
            } => {
                writeln!(writer, "{}ObjectDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  object_definition:", indent_str).unwrap();
                self.dump_node_impl(writer, *object_definition, indent + 2);
                if !expression.is_empty() {
                    writeln!(writer, "{}  expression:", indent_str).unwrap();
                    self.dump_node_impl(writer, *expression, indent + 2);
                }
                writeln!(writer, "{}  aliased_present: {}", indent_str, aliased_present).unwrap();
                writeln!(writer, "{}  constant_present: {}", indent_str, constant_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ProtectedTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                protected_definition,
            } => {
                writeln!(writer, "{}ProtectedTypeDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                if !discriminant_specifications.is_empty() {
                    writeln!(writer, "{}  discriminant_specifications: [", indent_str).unwrap();
                    for spec in discriminant_specifications {
                        self.dump_node_impl(writer, *spec, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  protected_definition:", indent_str).unwrap();
                self.dump_node_impl(writer, *protected_definition, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::PrivateExtensionDeclaration {
                defining_identifier,
                discriminant_specifications,
                subtype_indication,
                unknown_discriminants_present,
                abstract_present,
            } => {
                writeln!(writer, "{}PrivateExtensionDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                if !discriminant_specifications.is_empty() {
                    writeln!(writer, "{}  discriminant_specifications: [", indent_str).unwrap();
                    for spec in discriminant_specifications {
                        self.dump_node_impl(writer, *spec, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  subtype_indication:", indent_str).unwrap();
                self.dump_node_impl(writer, *subtype_indication, indent + 2);
                writeln!(
                    writer,
                    "{}  unknown_discriminants_present: {}",
                    indent_str, unknown_discriminants_present
                );
                writeln!(writer, "{}  abstract_present: {}", indent_str, abstract_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::PrivateTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                unknown_discriminants_present,
                abstract_present,
                tagged_present,
                limited_present,
            } => {
                writeln!(writer, "{}PrivateTypeDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                if !discriminant_specifications.is_empty() {
                    writeln!(writer, "{}  discriminant_specifications: [", indent_str).unwrap();
                    for spec in discriminant_specifications {
                        self.dump_node_impl(writer, *spec, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(
                    writer,
                    "{}  unknown_discriminants_present: {}",
                    indent_str, unknown_discriminants_present
                );
                writeln!(writer, "{}  abstract_present: {}", indent_str, abstract_present).unwrap();
                writeln!(writer, "{}  tagged_present: {}", indent_str, tagged_present).unwrap();
                writeln!(writer, "{}  limited_present: {}", indent_str, limited_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::SubtypeDeclaration {
                defining_identifier,
                subtype_indication,
            } => {
                writeln!(writer, "{}SubtypeDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  subtype_indication:", indent_str).unwrap();
                self.dump_node_impl(writer, *subtype_indication, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::FunctionSpecification {
                defining_unit_name,
                parameter_specifications,
                subtype_mark,
            } => {
                writeln!(writer, "{}FunctionSpecification {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_unit_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_unit_name, indent + 2);
                if !parameter_specifications.is_empty() {
                    writeln!(writer, "{}  parameter_specifications: [", indent_str).unwrap();
                    for param in parameter_specifications {
                        self.dump_node_impl(writer, *param, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  subtype_mark:", indent_str).unwrap();
                self.dump_node_impl(writer, *subtype_mark, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ProcedureSpecification {
                defining_unit_name,
                parameter_specifications,
            } => {
                writeln!(writer, "{}ProcedureSpecification {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_unit_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_unit_name, indent + 2);
                if !parameter_specifications.is_empty() {
                    writeln!(writer, "{}  parameter_specifications: [", indent_str).unwrap();
                    for param in parameter_specifications {
                        self.dump_node_impl(writer, *param, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::EntryIndexSpecification {
                defining_identifier,
                discrete_subtype_definition,
            } => {
                writeln!(writer, "{}EntryIndexSpecification {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  discrete_subtype_definition:", indent_str).unwrap();
                self.dump_node_impl(writer, *discrete_subtype_definition, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::FreezeEntity => writeln!(writer, "{}FreezeEntity", indent_str).unwrap(),
            AstNode::AccessFunctionDefinition {
                parameter_specifications,
                subtype_mark,
                protected_present,
            } => {
                writeln!(writer, "{}AccessFunctionDefinition {{", indent_str).unwrap();
                if !parameter_specifications.is_empty() {
                    writeln!(writer, "{}  parameter_specifications: [", indent_str).unwrap();
                    for param in parameter_specifications {
                        self.dump_node_impl(writer, *param, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  subtype_mark:", indent_str).unwrap();
                self.dump_node_impl(writer, *subtype_mark, indent + 2);
                writeln!(writer, "{}  protected_present: {}", indent_str, protected_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::AccessProcedureDefinition {
                parameter_specifications,
                protected_present,
            } => {
                writeln!(writer, "{}AccessProcedureDefinition {{", indent_str).unwrap();
                if !parameter_specifications.is_empty() {
                    writeln!(writer, "{}  parameter_specifications: [", indent_str).unwrap();
                    for param in parameter_specifications {
                        self.dump_node_impl(writer, *param, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  protected_present: {}", indent_str, protected_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::TaskTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                task_definition,
            } => {
                writeln!(writer, "{}TaskTypeDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                if !discriminant_specifications.is_empty() {
                    writeln!(writer, "{}  discriminant_specifications: [", indent_str).unwrap();
                    for spec in discriminant_specifications {
                        self.dump_node_impl(writer, *spec, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  task_definition:", indent_str).unwrap();
                self.dump_node_impl(writer, *task_definition, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::PackageBodyStub { defining_identifier } => {
                writeln!(writer, "{}PackageBodyStub {{ defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ProtectedBodyStub { defining_identifier } => {
                writeln!(writer, "{}ProtectedBodyStub {{ defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::SubprogramBodyStub { specification } => {
                writeln!(writer, "{}SubprogramBodyStub {{ specification:", indent_str).unwrap();
                self.dump_node_impl(writer, *specification, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::TaskBodyStub { defining_identifier } => {
                writeln!(writer, "{}TaskBodyStub {{ defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::FunctionInstantiation {
                defining_unit_name,
                name,
                generic_associations,
            } => {
                writeln!(writer, "{}FunctionInstantiation {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_unit_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_unit_name, indent + 2);
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                if !generic_associations.is_empty() {
                    writeln!(writer, "{}  generic_associations: [", indent_str).unwrap();
                    for assoc in generic_associations {
                        self.dump_node_impl(writer, *assoc, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::PackageInstantiation {
                defining_unit_name,
                name,
                generic_associations,
            } => {
                writeln!(writer, "{}PackageInstantiation {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_unit_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_unit_name, indent + 2);
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                if !generic_associations.is_empty() {
                    writeln!(writer, "{}  generic_associations: [", indent_str).unwrap();
                    for assoc in generic_associations {
                        self.dump_node_impl(writer, *assoc, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ProcedureInstantiation {
                defining_unit_name,
                name,
                generic_associations,
            } => {
                writeln!(writer, "{}ProcedureInstantiation {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_unit_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_unit_name, indent + 2);
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                if !generic_associations.is_empty() {
                    writeln!(writer, "{}  generic_associations: [", indent_str).unwrap();
                    for assoc in generic_associations {
                        self.dump_node_impl(writer, *assoc, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::PackageBody {
                defining_unit_name,
                declarations,
                handled_statement_sequence,
                bad_is_detected,
            } => {
                writeln!(writer, "{}PackageBody {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_unit_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_unit_name, indent + 2);
                if !declarations.is_empty() {
                    writeln!(writer, "{}  declarations: [", indent_str).unwrap();
                    for decl in declarations {
                        self.dump_node_impl(writer, *decl, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  handled_statement_sequence:", indent_str).unwrap();
                self.dump_node_impl(writer, *handled_statement_sequence, indent + 2);
                writeln!(writer, "{}  bad_is_detected: {}", indent_str, bad_is_detected).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::SubprogramBody {
                specification,
                declarations,
                handled_statement_sequence,
                bad_is_detected,
            } => {
                writeln!(writer, "{}SubprogramBody {{", indent_str).unwrap();
                writeln!(writer, "{}  specification:", indent_str).unwrap();
                self.dump_node_impl(writer, *specification, indent + 2);
                if !declarations.is_empty() {
                    writeln!(writer, "{}  declarations: [", indent_str).unwrap();
                    for decl in declarations {
                        self.dump_node_impl(writer, *decl, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  handled_statement_sequence:", indent_str).unwrap();
                self.dump_node_impl(writer, *handled_statement_sequence, indent + 2);
                writeln!(writer, "{}  bad_is_detected: {}", indent_str, bad_is_detected).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ProtectedBody {
                defining_identifier,
                declarations,
            } => {
                writeln!(writer, "{}ProtectedBody {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                if !declarations.is_empty() {
                    writeln!(writer, "{}  declarations: [", indent_str).unwrap();
                    for d in declarations {
                        self.dump_node_impl(writer, *d, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::TaskBody {
                defining_identifier,
                declarations,
                handled_statement_sequence,
                bad_is_detected,
            } => {
                writeln!(writer, "{}TaskBody {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                if !declarations.is_empty() {
                    writeln!(writer, "{}  declarations: [", indent_str).unwrap();
                    for d in declarations {
                        self.dump_node_impl(writer, *d, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  handled_statement_sequence:", indent_str).unwrap();
                self.dump_node_impl(writer, *handled_statement_sequence, indent + 2);
                writeln!(writer, "{}  bad_is_detected: {}", indent_str, bad_is_detected).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ImplicitLabelDeclaration => writeln!(writer, "{}ImplicitLabelDeclaration", indent_str).unwrap(),
            AstNode::PackageDeclaration { specification } => {
                writeln!(writer, "{}PackageDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  specification:", indent_str).unwrap();
                self.dump_node_impl(writer, *specification, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::SingleTaskDeclaration {
                defining_identifier,
                task_definition,
            } => {
                writeln!(writer, "{}SingleTaskDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  task_definition:", indent_str).unwrap();
                self.dump_node_impl(writer, *task_definition, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::SubprogramDeclaration { specification } => {
                writeln!(writer, "{}SubprogramDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  specification:", indent_str).unwrap();
                self.dump_node_impl(writer, *specification, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::UsePackageClause { names } => {
                writeln!(writer, "{}UsePackageClause {{", indent_str).unwrap();
                if !names.is_empty() {
                    writeln!(writer, "{}  names: [", indent_str).unwrap();
                    for n in names {
                        self.dump_node_impl(writer, *n, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::GenericPackageDeclaration {
                specification,
                generic_formal_declarations,
            } => {
                writeln!(writer, "{}GenericPackageDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  specification:", indent_str).unwrap();
                self.dump_node_impl(writer, *specification, indent + 2);
                if !generic_formal_declarations.is_empty() {
                    writeln!(writer, "{}  generic_formal_declarations: [", indent_str).unwrap();
                    for decl in generic_formal_declarations {
                        self.dump_node_impl(writer, *decl, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::GenericSubprogramDeclaration {
                specification,
                generic_formal_declarations,
            } => {
                writeln!(writer, "{}GenericSubprogramDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  specification:", indent_str).unwrap();
                self.dump_node_impl(writer, *specification, indent + 2);
                if !generic_formal_declarations.is_empty() {
                    writeln!(writer, "{}  generic_formal_declarations: [", indent_str).unwrap();
                    for decl in generic_formal_declarations {
                        self.dump_node_impl(writer, *decl, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ConstrainedArrayDefinition {
                discrete_subtype_definitions,
                component_definition,
            } => {
                writeln!(writer, "{}ConstrainedArrayDefinition {{", indent_str).unwrap();
                if !discrete_subtype_definitions.is_empty() {
                    writeln!(writer, "{}  discrete_subtype_definitions: [", indent_str).unwrap();
                    for def in discrete_subtype_definitions {
                        self.dump_node_impl(writer, *def, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  component_definition:", indent_str).unwrap();
                self.dump_node_impl(writer, *component_definition, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::UnconstrainedArrayDefinition {
                subtype_marks,
                component_definition,
            } => {
                writeln!(writer, "{}UnconstrainedArrayDefinition {{", indent_str).unwrap();
                if !subtype_marks.is_empty() {
                    writeln!(writer, "{}  subtype_marks: [", indent_str).unwrap();
                    for mark in subtype_marks {
                        self.dump_node_impl(writer, *mark, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  component_definition:", indent_str).unwrap();
                self.dump_node_impl(writer, *component_definition, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ExceptionRenamingDeclaration {
                defining_identifier,
                name,
            } => {
                writeln!(writer, "{}ExceptionRenamingDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ObjectRenamingDeclaration {
                defining_identifier,
                subtype_mark,
                name,
            } => {
                writeln!(writer, "{}ObjectRenamingDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  subtype_mark:", indent_str).unwrap();
                self.dump_node_impl(writer, *subtype_mark, indent + 2);
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::PackageRenamingDeclaration {
                defining_unit_name,
                name,
            } => {
                writeln!(writer, "{}PackageRenamingDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_unit_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_unit_name, indent + 2);
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::SubprogramRenamingDeclaration { name, specification } => {
                writeln!(writer, "{}SubprogramRenamingDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}  specification:", indent_str).unwrap();
                self.dump_node_impl(writer, *specification, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::GenericFunctionRenamingDeclaration {
                defining_unit_name,
                name,
            } => {
                writeln!(writer, "{}GenericFunctionRenamingDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_unit_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_unit_name, indent + 2);
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::GenericPackageRenamingDeclaration {
                defining_unit_name,
                name,
            } => {
                writeln!(writer, "{}GenericPackageRenamingDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_unit_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_unit_name, indent + 2);
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::GenericProcedureRenamingDeclaration {
                defining_unit_name,
                name,
            } => {
                writeln!(writer, "{}GenericProcedureRenamingDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_unit_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_unit_name, indent + 2);
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::AbortStatement { names } => {
                writeln!(writer, "{}AbortStatement {{", indent_str).unwrap();
                if !names.is_empty() {
                    writeln!(writer, "{}  names: [", indent_str).unwrap();
                    for n in names {
                        self.dump_node_impl(writer, *n, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::AcceptStatement {
                entry_direct_name,
                parameter_specifications,
                entry_index,
                handled_statement_sequence,
            } => {
                writeln!(writer, "{}AcceptStatement {{", indent_str).unwrap();
                writeln!(writer, "{}  entry_direct_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *entry_direct_name, indent + 2);
                if !parameter_specifications.is_empty() {
                    writeln!(writer, "{}  parameter_specifications: [", indent_str).unwrap();
                    for p in parameter_specifications {
                        self.dump_node_impl(writer, *p, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !entry_index.is_empty() {
                    writeln!(writer, "{}  entry_index:", indent_str).unwrap();
                    self.dump_node_impl(writer, *entry_index, indent + 2);
                }
                writeln!(writer, "{}  handled_statement_sequence:", indent_str).unwrap();
                self.dump_node_impl(writer, *handled_statement_sequence, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::AssignmentStatement { name, expression } => {
                writeln!(writer, "{}AssignmentStatement {{", indent_str).unwrap();
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::AsynchronousSelect {
                triggering_alternative,
                abortable_part,
            } => {
                writeln!(writer, "{}AsynchronousSelect {{", indent_str).unwrap();
                writeln!(writer, "{}  triggering_alternative:", indent_str).unwrap();
                self.dump_node_impl(writer, *triggering_alternative, indent + 2);
                writeln!(writer, "{}  abortable_part:", indent_str).unwrap();
                self.dump_node_impl(writer, *abortable_part, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::BlockStatement {
                identifier,
                declarations,
                handled_statement_sequence,
                has_created_identifier,
                bad_is_detected,
            } => {
                writeln!(writer, "{}BlockStatement {{", indent_str).unwrap();
                writeln!(writer, "{}  identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *identifier, indent + 2);
                if !declarations.is_empty() {
                    writeln!(writer, "{}  declarations: [", indent_str).unwrap();
                    for d in declarations {
                        self.dump_node_impl(writer, *d, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  handled_statement_sequence:", indent_str).unwrap();
                self.dump_node_impl(writer, *handled_statement_sequence, indent + 2);
                writeln!(
                    writer,
                    "{}  has_created_identifier: {}",
                    indent_str, has_created_identifier
                )
                .unwrap();
                writeln!(writer, "{}  bad_is_detected: {}", indent_str, bad_is_detected).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::CaseStatement {
                expression,
                alternatives,
            } => {
                writeln!(writer, "{}CaseStatement {{", indent_str).unwrap();
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                if !alternatives.is_empty() {
                    writeln!(writer, "{}  alternatives: [", indent_str).unwrap();
                    for alt in alternatives {
                        self.dump_node_impl(writer, *alt, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::CodeStatement { expression } => {
                writeln!(writer, "{}CodeStatement {{", indent_str).unwrap();
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ConditionalEntryCall {
                entry_call_alternative,
                else_statements,
            } => {
                writeln!(writer, "{}ConditionalEntryCall {{", indent_str).unwrap();
                writeln!(writer, "{}  entry_call_alternative:", indent_str).unwrap();
                self.dump_node_impl(writer, *entry_call_alternative, indent + 2);
                if !else_statements.is_empty() {
                    writeln!(writer, "{}  else_statements: [", indent_str).unwrap();
                    for s in else_statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::DelayRelativeStatement { expression } => {
                writeln!(writer, "{}DelayRelativeStatement {{", indent_str).unwrap();
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::DelayUntilStatement { expression } => {
                writeln!(writer, "{}DelayUntilStatement {{", indent_str).unwrap();
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::EntryCallStatement => writeln!(writer, "{}EntryCallStatement", indent_str).unwrap(),
            AstNode::FreeStatement => writeln!(writer, "{}FreeStatement", indent_str).unwrap(),
            AstNode::GotoStatement { name } => {
                writeln!(writer, "{}GotoStatement {{", indent_str).unwrap();
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::LoopStatement {
                identifier,
                iteration_scheme,
                statements,
                has_created_identifier,
            } => {
                writeln!(writer, "{}LoopStatement {{", indent_str).unwrap();
                writeln!(writer, "{}  identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *identifier, indent + 2);
                if !iteration_scheme.is_empty() {
                    writeln!(writer, "{}  iteration_scheme:", indent_str).unwrap();
                    self.dump_node_impl(writer, *iteration_scheme, indent + 2);
                }
                if !statements.is_empty() {
                    writeln!(writer, "{}  statements: [", indent_str).unwrap();
                    for s in statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(
                    writer,
                    "{}  has_created_identifier: {}",
                    indent_str, has_created_identifier
                )
                .unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::NullStatement => writeln!(writer, "{}NullStatement", indent_str).unwrap(),
            AstNode::RaiseStatement { name } => {
                writeln!(writer, "{}RaiseStatement {{", indent_str).unwrap();
                if !name.is_empty() {
                    writeln!(writer, "{}  name:", indent_str).unwrap();
                    self.dump_node_impl(writer, *name, indent + 2);
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::RequeueStatement { name, abort_present } => {
                writeln!(writer, "{}RequeueStatement {{", indent_str).unwrap();
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}  abort_present: {}", indent_str, abort_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ReturnStatement { expression } => {
                writeln!(writer, "{}ReturnStatement {{", indent_str).unwrap();
                if !expression.is_empty() {
                    writeln!(writer, "{}  expression:", indent_str).unwrap();
                    self.dump_node_impl(writer, *expression, indent + 2);
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::SelectiveAccept {
                selective_alternatives,
                else_statements,
            } => {
                writeln!(writer, "{}SelectiveAccept {{", indent_str).unwrap();
                if !selective_alternatives.is_empty() {
                    writeln!(writer, "{}  selective_alternatives: [", indent_str).unwrap();
                    for alt in selective_alternatives {
                        self.dump_node_impl(writer, *alt, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !else_statements.is_empty() {
                    writeln!(writer, "{}  else_statements: [", indent_str).unwrap();
                    for s in else_statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::TimedEntryCall {
                entry_call_alternative,
                delay_alternative,
            } => {
                writeln!(writer, "{}TimedEntryCall {{", indent_str).unwrap();
                writeln!(writer, "{}  entry_call_alternative:", indent_str).unwrap();
                self.dump_node_impl(writer, *entry_call_alternative, indent + 2);
                writeln!(writer, "{}  delay_alternative:", indent_str).unwrap();
                self.dump_node_impl(writer, *delay_alternative, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ExitStatement { name, condition } => {
                writeln!(writer, "{}ExitStatement {{", indent_str).unwrap();
                if !name.is_empty() {
                    writeln!(writer, "{}  name:", indent_str).unwrap();
                    self.dump_node_impl(writer, *name, indent + 2);
                }
                if !condition.is_empty() {
                    writeln!(writer, "{}  condition:", indent_str).unwrap();
                    self.dump_node_impl(writer, *condition, indent + 2);
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::IfStatement {
                condition,
                then_statements,
                elsif_parts,
                else_statements,
            } => {
                writeln!(writer, "{}IfStatement {{", indent_str).unwrap();
                writeln!(writer, "{}  condition:", indent_str).unwrap();
                self.dump_node_impl(writer, *condition, indent + 2);
                if !then_statements.is_empty() {
                    writeln!(writer, "{}  then_statements: [", indent_str).unwrap();
                    for s in then_statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !elsif_parts.is_empty() {
                    writeln!(writer, "{}  elsif_parts: [", indent_str).unwrap();
                    for p in elsif_parts {
                        self.dump_node_impl(writer, *p, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !else_statements.is_empty() {
                    writeln!(writer, "{}  else_statements: [", indent_str).unwrap();
                    for s in else_statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::AcceptAlternative {
                accept_statement,
                statements,
                condition,
            } => {
                writeln!(writer, "{}AcceptAlternative {{", indent_str).unwrap();
                writeln!(writer, "{}  accept_statement:", indent_str).unwrap();
                self.dump_node_impl(writer, *accept_statement, indent + 2);
                if !statements.is_empty() {
                    writeln!(writer, "{}  statements: [", indent_str).unwrap();
                    for s in statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !condition.is_empty() {
                    writeln!(writer, "{}  condition:", indent_str).unwrap();
                    self.dump_node_impl(writer, *condition, indent + 2);
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::DelayAlternative {
                delay_statement,
                statements,
                condition,
            } => {
                writeln!(writer, "{}DelayAlternative {{", indent_str).unwrap();
                writeln!(writer, "{}  delay_statement:", indent_str).unwrap();
                self.dump_node_impl(writer, *delay_statement, indent + 2);
                if !statements.is_empty() {
                    writeln!(writer, "{}  statements: [", indent_str).unwrap();
                    for s in statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !condition.is_empty() {
                    writeln!(writer, "{}  condition:", indent_str).unwrap();
                    self.dump_node_impl(writer, *condition, indent + 2);
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ElsifPart {
                condition,
                then_statements,
            } => {
                writeln!(writer, "{}ElsifPart {{", indent_str).unwrap();
                writeln!(writer, "{}  condition:", indent_str).unwrap();
                self.dump_node_impl(writer, *condition, indent + 2);
                if !then_statements.is_empty() {
                    writeln!(writer, "{}  then_statements: [", indent_str).unwrap();
                    for s in then_statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::EntryBodyFormalPart {
                entry_index_specification,
                parameter_specifications,
                condition,
            } => {
                writeln!(writer, "{}EntryBodyFormalPart {{", indent_str).unwrap();
                if !entry_index_specification.is_empty() {
                    writeln!(writer, "{}  entry_index_specification:", indent_str).unwrap();
                    self.dump_node_impl(writer, *entry_index_specification, indent + 2);
                }
                if !parameter_specifications.is_empty() {
                    writeln!(writer, "{}  parameter_specifications: [", indent_str).unwrap();
                    for p in parameter_specifications {
                        self.dump_node_impl(writer, *p, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !condition.is_empty() {
                    writeln!(writer, "{}  condition:", indent_str).unwrap();
                    self.dump_node_impl(writer, *condition, indent + 2);
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::IterationScheme {
                condition,
                loop_parameter_specification,
            } => {
                writeln!(writer, "{}IterationScheme {{", indent_str).unwrap();
                if !condition.is_empty() {
                    writeln!(writer, "{}  condition:", indent_str).unwrap();
                    self.dump_node_impl(writer, *condition, indent + 2);
                }
                if !loop_parameter_specification.is_empty() {
                    writeln!(writer, "{}  loop_parameter_specification:", indent_str).unwrap();
                    self.dump_node_impl(writer, *loop_parameter_specification, indent + 2);
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::TerminateAlternative { condition } => {
                writeln!(writer, "{}TerminateAlternative {{", indent_str).unwrap();
                if !condition.is_empty() {
                    writeln!(writer, "{}  condition:", indent_str).unwrap();
                    self.dump_node_impl(writer, *condition, indent + 2);
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::AbortablePart { statements } => {
                writeln!(writer, "{}AbortablePart {{", indent_str).unwrap();
                if !statements.is_empty() {
                    writeln!(writer, "{}  statements: [", indent_str).unwrap();
                    for s in statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::AbstractSubprogramDeclaration { specification } => {
                writeln!(writer, "{}AbstractSubprogramDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  specification:", indent_str).unwrap();
                self.dump_node_impl(writer, *specification, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::AccessDefinition { subtype_mark } => {
                writeln!(writer, "{}AccessDefinition {{", indent_str).unwrap();
                writeln!(writer, "{}  subtype_mark:", indent_str).unwrap();
                self.dump_node_impl(writer, *subtype_mark, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::AccessToObjectDefinition {
                subtype_indication,
                all_present,
                constant_present,
            } => {
                writeln!(writer, "{}AccessToObjectDefinition {{", indent_str).unwrap();
                writeln!(writer, "{}  subtype_indication:", indent_str).unwrap();
                self.dump_node_impl(writer, *subtype_indication, indent + 2);
                writeln!(writer, "{}  all_present: {}", indent_str, all_present).unwrap();
                writeln!(writer, "{}  constant_present: {}", indent_str, constant_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::CaseStatementAlternative {
                discrete_choices,
                statements,
            } => {
                writeln!(writer, "{}CaseStatementAlternative {{", indent_str).unwrap();
                if !discrete_choices.is_empty() {
                    writeln!(writer, "{}  discrete_choices: [", indent_str).unwrap();
                    for c in discrete_choices {
                        self.dump_node_impl(writer, *c, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !statements.is_empty() {
                    writeln!(writer, "{}  statements: [", indent_str).unwrap();
                    for s in statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::CompilationUnit {
                context_items,
                unit,
                aux_decls_node,
                private_present,
            } => {
                writeln!(writer, "{}CompilationUnit {{", indent_str).unwrap();
                if !context_items.is_empty() {
                    writeln!(writer, "{}  context_items: [", indent_str).unwrap();
                    for item in context_items {
                        self.dump_node_impl(writer, *item, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  unit:", indent_str).unwrap();
                self.dump_node_impl(writer, *unit, indent + 2);
                if !aux_decls_node.is_empty() {
                    writeln!(writer, "{}  aux_decls_node:", indent_str).unwrap();
                    self.dump_node_impl(writer, *aux_decls_node, indent + 2);
                }
                writeln!(writer, "{}  private_present: {}", indent_str, private_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::CompilationUnitAux => writeln!(writer, "{}CompilationUnitAux", indent_str).unwrap(),
            AstNode::ComponentAssociation { choices, expression } => {
                writeln!(writer, "{}ComponentAssociation {{", indent_str).unwrap();
                if !choices.is_empty() {
                    writeln!(writer, "{}  choices: [", indent_str).unwrap();
                    for c in choices {
                        self.dump_node_impl(writer, *c, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ComponentDefinition {
                subtype_indication,
                aliased_present,
            } => {
                writeln!(writer, "{}ComponentDefinition {{", indent_str).unwrap();
                writeln!(writer, "{}  subtype_indication:", indent_str).unwrap();
                self.dump_node_impl(writer, *subtype_indication, indent + 2);
                writeln!(writer, "{}  aliased_present: {}", indent_str, aliased_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ComponentList {
                component_items,
                variant_part,
                null_present,
            } => {
                writeln!(writer, "{}ComponentList {{", indent_str).unwrap();
                if !component_items.is_empty() {
                    writeln!(writer, "{}  component_items: [", indent_str).unwrap();
                    for item in component_items {
                        self.dump_node_impl(writer, *item, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !variant_part.is_empty() {
                    writeln!(writer, "{}  variant_part:", indent_str).unwrap();
                    self.dump_node_impl(writer, *variant_part, indent + 2);
                }
                writeln!(writer, "{}  null_present: {}", indent_str, null_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::DerivedTypeDefinition {
                subtype_indication,
                record_extension_part,
                abstract_present,
            } => {
                writeln!(writer, "{}DerivedTypeDefinition {{", indent_str).unwrap();
                writeln!(writer, "{}  subtype_indication:", indent_str).unwrap();
                self.dump_node_impl(writer, *subtype_indication, indent + 2);
                if !record_extension_part.is_empty() {
                    writeln!(writer, "{}  record_extension_part:", indent_str).unwrap();
                    self.dump_node_impl(writer, *record_extension_part, indent + 2);
                }
                writeln!(writer, "{}  abstract_present: {}", indent_str, abstract_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::DecimalFixedPointDefinition {
                delta_expression,
                digits_expression,
                real_range_specification,
            } => {
                writeln!(writer, "{}DecimalFixedPointDefinition {{", indent_str).unwrap();
                writeln!(writer, "{}  delta_expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *delta_expression, indent + 2);
                writeln!(writer, "{}  digits_expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *digits_expression, indent + 2);
                writeln!(writer, "{}  real_range_specification:", indent_str).unwrap();
                self.dump_node_impl(writer, *real_range_specification, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::DefiningProgramUnitName {
                name,
                defining_identifier,
            } => {
                writeln!(writer, "{}DefiningProgramUnitName {{", indent_str).unwrap();
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::DeltaConstraint {
                delta_expression,
                range_constraint,
            } => {
                writeln!(writer, "{}DeltaConstraint {{", indent_str).unwrap();
                writeln!(writer, "{}  delta_expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *delta_expression, indent + 2);
                writeln!(writer, "{}  range_constraint:", indent_str).unwrap();
                self.dump_node_impl(writer, *range_constraint, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::Designator { name, identifier } => {
                writeln!(writer, "{}Designator {{", indent_str).unwrap();
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}  identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *identifier, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::DigitsConstraint {
                digits_expression,
                range_constraint,
            } => {
                writeln!(writer, "{}DigitsConstraint {{", indent_str).unwrap();
                writeln!(writer, "{}  digits_expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *digits_expression, indent + 2);
                writeln!(writer, "{}  range_constraint:", indent_str).unwrap();
                self.dump_node_impl(writer, *range_constraint, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::DiscriminantAssociation {
                selector_names,
                expression,
            } => {
                writeln!(writer, "{}DiscriminantAssociation {{", indent_str).unwrap();
                if !selector_names.is_empty() {
                    writeln!(writer, "{}  selector_names: [", indent_str).unwrap();
                    for n in selector_names {
                        self.dump_node_impl(writer, *n, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::DiscriminantSpecification {
                defining_identifier,
                discriminant_type,
                expression,
            } => {
                writeln!(writer, "{}DiscriminantSpecification {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  discriminant_type:", indent_str).unwrap();
                self.dump_node_impl(writer, *discriminant_type, indent + 2);
                if !expression.is_empty() {
                    writeln!(writer, "{}  expression:", indent_str).unwrap();
                    self.dump_node_impl(writer, *expression, indent + 2);
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::EnumerationTypeDefinition { literals } => {
                writeln!(writer, "{}EnumerationTypeDefinition {{", indent_str).unwrap();
                if !literals.is_empty() {
                    writeln!(writer, "{}  literals: [", indent_str).unwrap();
                    for lit in literals {
                        self.dump_node_impl(writer, *lit, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::EntryBody {
                defining_identifier,
                entry_body_formal_part,
                condition,
                declarations,
                handled_statement_sequence,
                bad_is_detected,
            } => {
                writeln!(writer, "{}EntryBody {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  entry_body_formal_part:", indent_str).unwrap();
                self.dump_node_impl(writer, *entry_body_formal_part, indent + 2);
                if !condition.is_empty() {
                    writeln!(writer, "{}  condition:", indent_str).unwrap();
                    self.dump_node_impl(writer, *condition, indent + 2);
                }
                if !declarations.is_empty() {
                    writeln!(writer, "{}  declarations: [", indent_str).unwrap();
                    for d in declarations {
                        self.dump_node_impl(writer, *d, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  handled_statement_sequence:", indent_str).unwrap();
                self.dump_node_impl(writer, *handled_statement_sequence, indent + 2);
                writeln!(writer, "{}  bad_is_detected: {}", indent_str, bad_is_detected).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::EntryCallAlternative {
                entry_call_statement,
                statements,
            } => {
                writeln!(writer, "{}EntryCallAlternative {{", indent_str).unwrap();
                writeln!(writer, "{}  entry_call_statement:", indent_str).unwrap();
                self.dump_node_impl(writer, *entry_call_statement, indent + 2);
                if !statements.is_empty() {
                    writeln!(writer, "{}  statements: [", indent_str).unwrap();
                    for s in statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ExceptionDeclaration { defining_identifier } => {
                writeln!(writer, "{}ExceptionDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ExceptionHandler {
                exception_choices,
                choice_parameter,
                statements,
            } => {
                writeln!(writer, "{}ExceptionHandler {{", indent_str).unwrap();
                if !exception_choices.is_empty() {
                    writeln!(writer, "{}  exception_choices: [", indent_str).unwrap();
                    for c in exception_choices {
                        self.dump_node_impl(writer, *c, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !choice_parameter.is_empty() {
                    writeln!(writer, "{}  choice_parameter:", indent_str).unwrap();
                    self.dump_node_impl(writer, *choice_parameter, indent + 2);
                }
                if !statements.is_empty() {
                    writeln!(writer, "{}  statements: [", indent_str).unwrap();
                    for s in statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::FloatingPointDefinition {
                digits_expression,
                real_range_specification,
            } => {
                writeln!(writer, "{}FloatingPointDefinition {{", indent_str).unwrap();
                writeln!(writer, "{}  digits_expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *digits_expression, indent + 2);
                writeln!(writer, "{}  real_range_specification:", indent_str).unwrap();
                self.dump_node_impl(writer, *real_range_specification, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::FormalSubprogramDeclaration {
                specification,
                default_name,
                box_present,
            } => {
                writeln!(writer, "{}FormalSubprogramDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  specification:", indent_str).unwrap();
                self.dump_node_impl(writer, *specification, indent + 2);
                if !default_name.is_empty() {
                    writeln!(writer, "{}  default_name:", indent_str).unwrap();
                    self.dump_node_impl(writer, *default_name, indent + 2);
                }
                writeln!(writer, "{}  box_present: {}", indent_str, box_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::FormalDecimalFixedPointDefinition => {
                writeln!(writer, "{}FormalDecimalFixedPointDefinition", indent_str).unwrap()
            }
            AstNode::FormalDerivedTypeDefinition {
                subtype_mark,
                abstract_present,
                private_present,
            } => {
                writeln!(writer, "{}FormalDerivedTypeDefinition {{", indent_str).unwrap();
                writeln!(writer, "{}  subtype_mark:", indent_str).unwrap();
                self.dump_node_impl(writer, *subtype_mark, indent + 2);
                writeln!(writer, "{}  abstract_present: {}", indent_str, abstract_present).unwrap();
                writeln!(writer, "{}  private_present: {}", indent_str, private_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::FormalDiscreteTypeDefinition => {
                writeln!(writer, "{}FormalDiscreteTypeDefinition", indent_str).unwrap()
            }
            AstNode::FormalFloatingPointDefinition => {
                writeln!(writer, "{}FormalFloatingPointDefinition", indent_str).unwrap()
            }
            AstNode::FormalModularTypeDefinition => {
                writeln!(writer, "{}FormalModularTypeDefinition", indent_str).unwrap()
            }
            AstNode::FormalOrdinaryFixedPointDefinition => {
                writeln!(writer, "{}FormalOrdinaryFixedPointDefinition", indent_str).unwrap()
            }
            AstNode::FormalPackageDeclaration {
                defining_identifier,
                name,
                generic_associations,
                box_present,
            } => {
                writeln!(writer, "{}FormalPackageDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                if !generic_associations.is_empty() {
                    writeln!(writer, "{}  generic_associations: [", indent_str).unwrap();
                    for assoc in generic_associations {
                        self.dump_node_impl(writer, *assoc, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  box_present: {}", indent_str, box_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::FormalPrivateTypeDefinition {
                abstract_present,
                tagged_present,
                limited_present,
            } => {
                writeln!(writer, "{}FormalPrivateTypeDefinition {{", indent_str).unwrap();
                writeln!(writer, "{}  abstract_present: {}", indent_str, abstract_present).unwrap();
                writeln!(writer, "{}  tagged_present: {}", indent_str, tagged_present).unwrap();
                writeln!(writer, "{}  limited_present: {}", indent_str, limited_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::FormalSignedIntegerTypeDefinition => {
                writeln!(writer, "{}FormalSignedIntegerTypeDefinition", indent_str).unwrap()
            }
            AstNode::GenericAssociation {
                selector_name,
                explicit_generic_actual_parameter,
            } => {
                writeln!(writer, "{}GenericAssociation {{", indent_str).unwrap();
                if !selector_name.is_empty() {
                    writeln!(writer, "{}  selector_name:", indent_str).unwrap();
                    self.dump_node_impl(writer, *selector_name, indent + 2);
                }
                writeln!(writer, "{}  explicit_generic_actual_parameter:", indent_str).unwrap();
                self.dump_node_impl(writer, *explicit_generic_actual_parameter, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::HandledSequenceOfStatements {
                statements,
                exception_handlers,
            } => {
                writeln!(writer, "{}HandledSequenceOfStatements {{", indent_str).unwrap();
                if !statements.is_empty() {
                    writeln!(writer, "{}  statements: [", indent_str).unwrap();
                    for s in statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !exception_handlers.is_empty() {
                    writeln!(writer, "{}  exception_handlers: [", indent_str).unwrap();
                    for h in exception_handlers {
                        self.dump_node_impl(writer, *h, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::IndexOrDiscriminantConstraint { constraints } => {
                writeln!(writer, "{}IndexOrDiscriminantConstraint {{", indent_str).unwrap();
                if !constraints.is_empty() {
                    writeln!(writer, "{}  constraints: [", indent_str).unwrap();
                    for c in constraints {
                        self.dump_node_impl(writer, *c, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ItypeReference => writeln!(writer, "{}ItypeReference", indent_str).unwrap(),
            AstNode::Label { identifier } => {
                writeln!(writer, "{}Label {{", indent_str).unwrap();
                writeln!(writer, "{}  identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *identifier, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ModularTypeDefinition { expression } => {
                writeln!(writer, "{}ModularTypeDefinition {{", indent_str).unwrap();
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::NumberDeclaration {
                defining_identifier,
                expression,
            } => {
                writeln!(writer, "{}NumberDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OrdinaryFixedPointDefinition {
                delta_expression,
                real_range_specification,
            } => {
                writeln!(writer, "{}OrdinaryFixedPointDefinition {{", indent_str).unwrap();
                writeln!(writer, "{}  delta_expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *delta_expression, indent + 2);
                writeln!(writer, "{}  real_range_specification:", indent_str).unwrap();
                self.dump_node_impl(writer, *real_range_specification, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::OthersChoice => writeln!(writer, "{}OthersChoice", indent_str).unwrap(),
            AstNode::PackageSpecification {
                defining_unit_name,
                visible_declarations,
                private_declarations,
            } => {
                writeln!(writer, "{}PackageSpecification {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_unit_name:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_unit_name, indent + 2);
                if !visible_declarations.is_empty() {
                    writeln!(writer, "{}  visible_declarations: [", indent_str).unwrap();
                    for d in visible_declarations {
                        self.dump_node_impl(writer, *d, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !private_declarations.is_empty() {
                    writeln!(writer, "{}  private_declarations: [", indent_str).unwrap();
                    for d in private_declarations {
                        self.dump_node_impl(writer, *d, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ParameterAssociation {
                selector_name,
                explicit_actual_parameter,
            } => {
                writeln!(writer, "{}ParameterAssociation {{", indent_str).unwrap();
                if !selector_name.is_empty() {
                    writeln!(writer, "{}  selector_name:", indent_str).unwrap();
                    self.dump_node_impl(writer, *selector_name, indent + 2);
                }
                writeln!(writer, "{}  explicit_actual_parameter:", indent_str).unwrap();
                self.dump_node_impl(writer, *explicit_actual_parameter, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ParameterSpecification {
                defining_identifier,
                parameter_type,
                mode,
                expression,
            } => {
                writeln!(writer, "{}ParameterSpecification {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  parameter_type:", indent_str).unwrap();
                self.dump_node_impl(writer, *parameter_type, indent + 2);
                writeln!(writer, "{}  mode: {:?}", indent_str, mode).unwrap();
                if !expression.is_empty() {
                    writeln!(writer, "{}  expression:", indent_str).unwrap();
                    self.dump_node_impl(writer, *expression, indent + 2);
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ProtectedDefinition {
                visible_declarations,
                private_declarations,
            } => {
                writeln!(writer, "{}ProtectedDefinition {{", indent_str).unwrap();
                if !visible_declarations.is_empty() {
                    writeln!(writer, "{}  visible_declarations: [", indent_str).unwrap();
                    for d in visible_declarations {
                        self.dump_node_impl(writer, *d, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !private_declarations.is_empty() {
                    writeln!(writer, "{}  private_declarations: [", indent_str).unwrap();
                    for d in private_declarations {
                        self.dump_node_impl(writer, *d, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::RangeConstraint { range_expression } => {
                writeln!(writer, "{}RangeConstraint {{", indent_str).unwrap();
                writeln!(writer, "{}  range_expression:", indent_str).unwrap();
                self.dump_node_impl(writer, *range_expression, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::RealRangeSpecification { low_bound, high_bound } => {
                writeln!(writer, "{}RealRangeSpecification {{", indent_str).unwrap();
                writeln!(writer, "{}  low_bound:", indent_str).unwrap();
                self.dump_node_impl(writer, *low_bound, indent + 2);
                writeln!(writer, "{}  high_bound:", indent_str).unwrap();
                self.dump_node_impl(writer, *high_bound, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::RecordDefinition {
                component_list,
                null_present,
                abstract_present,
                tagged_present,
                limited_present,
            } => {
                writeln!(writer, "{}RecordDefinition {{", indent_str).unwrap();
                writeln!(writer, "{}  component_list:", indent_str).unwrap();
                self.dump_node_impl(writer, *component_list, indent + 2);
                writeln!(writer, "{}  null_present: {}", indent_str, null_present).unwrap();
                writeln!(writer, "{}  abstract_present: {}", indent_str, abstract_present).unwrap();
                writeln!(writer, "{}  tagged_present: {}", indent_str, tagged_present).unwrap();
                writeln!(writer, "{}  limited_present: {}", indent_str, limited_present).unwrap();
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::SignedIntegerTypeDefinition { low_bound, high_bound } => {
                writeln!(writer, "{}SignedIntegerTypeDefinition {{", indent_str).unwrap();
                writeln!(writer, "{}  low_bound:", indent_str).unwrap();
                self.dump_node_impl(writer, *low_bound, indent + 2);
                writeln!(writer, "{}  high_bound:", indent_str).unwrap();
                self.dump_node_impl(writer, *high_bound, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::SingleProtectedDeclaration {
                defining_identifier,
                protected_definition,
            } => {
                writeln!(writer, "{}SingleProtectedDeclaration {{", indent_str).unwrap();
                writeln!(writer, "{}  defining_identifier:", indent_str).unwrap();
                self.dump_node_impl(writer, *defining_identifier, indent + 2);
                writeln!(writer, "{}  protected_definition:", indent_str).unwrap();
                self.dump_node_impl(writer, *protected_definition, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::Subunit { name, proper_body } => {
                writeln!(writer, "{}Subunit {{", indent_str).unwrap();
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}  proper_body:", indent_str).unwrap();
                self.dump_node_impl(writer, *proper_body, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::TaskDefinition {
                visible_declarations,
                private_declarations,
            } => {
                writeln!(writer, "{}TaskDefinition {{", indent_str).unwrap();
                if !visible_declarations.is_empty() {
                    writeln!(writer, "{}  visible_declarations: [", indent_str).unwrap();
                    for d in visible_declarations {
                        self.dump_node_impl(writer, *d, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                if !private_declarations.is_empty() {
                    writeln!(writer, "{}  private_declarations: [", indent_str).unwrap();
                    for d in private_declarations {
                        self.dump_node_impl(writer, *d, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::TriggeringAlternative {
                triggering_statement,
                statements,
            } => {
                writeln!(writer, "{}TriggeringAlternative {{", indent_str).unwrap();
                writeln!(writer, "{}  triggering_statement:", indent_str).unwrap();
                self.dump_node_impl(writer, *triggering_statement, indent + 2);
                if !statements.is_empty() {
                    writeln!(writer, "{}  statements: [", indent_str).unwrap();
                    for s in statements {
                        self.dump_node_impl(writer, *s, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::UseTypeClause { subtype_marks } => {
                writeln!(writer, "{}UseTypeClause {{", indent_str).unwrap();
                if !subtype_marks.is_empty() {
                    writeln!(writer, "{}  subtype_marks: [", indent_str).unwrap();
                    for mark in subtype_marks {
                        self.dump_node_impl(writer, *mark, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::ValidateUncheckedConversion => {
                writeln!(writer, "{}ValidateUncheckedConversion", indent_str).unwrap()
            }
            AstNode::Variant {
                discrete_choices,
                component_list,
            } => {
                writeln!(writer, "{}Variant {{", indent_str).unwrap();
                if !discrete_choices.is_empty() {
                    writeln!(writer, "{}  discrete_choices: [", indent_str).unwrap();
                    for c in discrete_choices {
                        self.dump_node_impl(writer, *c, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}  component_list:", indent_str).unwrap();
                self.dump_node_impl(writer, *component_list, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::VariantPart { name, variants } => {
                writeln!(writer, "{}VariantPart {{", indent_str).unwrap();
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                if !variants.is_empty() {
                    writeln!(writer, "{}  variants: [", indent_str).unwrap();
                    for v in variants {
                        self.dump_node_impl(writer, *v, indent + 2);
                    }
                    writeln!(writer, "{}  ]", indent_str).unwrap();
                }
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::WithClause { name } => {
                writeln!(writer, "{}WithClause {{", indent_str).unwrap();
                writeln!(writer, "{}  name:", indent_str).unwrap();
                self.dump_node_impl(writer, *name, indent + 2);
                writeln!(writer, "{}}}", indent_str).unwrap();
            }
            AstNode::WithTypeClause => writeln!(writer, "{}WithTypeClause", indent_str).unwrap(),
            AstNode::UnusedAtEnd => writeln!(writer, "{}UnusedAtEnd", indent_str).unwrap(),
        }
    }
}
