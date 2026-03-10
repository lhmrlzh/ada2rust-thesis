use std::{hash::Hash, ops::RangeInclusive, usize};
use strum::EnumDiscriminants;

use lexer::names::{AttributeKind, OpKind};
use lexer::token::Token;

use crate::common::NO_LOC;
use crate::mem::NodeId;
use crate::mode::Mode;
use crate::names::PragmaKind;
use crate::parser::Parser;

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
        defining_identifer: NodeId,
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
    pub(crate) pragmas_before: Vec<NodeId>, // 在该 node 前的 pragma
    pub(crate) pragmas_after: Vec<NodeId>,  // 在该 node 后的 pragma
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
        }
    }
}

impl Parser {
    pub fn dump_node(&self, node: NodeId) {
        self.dump_node_impl(node, 0);
    }

    fn dump_node_impl(&self, node: NodeId, indent: usize) {
        let indent_str = "  ".repeat(indent);

        let ast_node = match self.get_node(node) {
            Some(node) => node,
            None => {
                if node.is_empty() {
                    println!("{}AstNode::EMPTY", indent_str);
                } else if node.is_error() {
                    println!("{}AstNode::ERROR", indent_str);
                } else {
                    println!("{}Error NodeId: {:?}", indent_str, node);
                }
                return;
            }
        };

        match ast_node {
            AstNode::UnusedAtStart => println!("{}UnusedAtStart", indent_str),
            AstNode::AtClause { identifier, expression } => {
                println!("{}AtClause {{", indent_str);
                println!("{}  identifier:", indent_str);
                self.dump_node_impl(*identifier, indent + 2);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ComponentClause {
                component_name,
                position,
                first_bit,
                last_bit,
            } => {
                println!("{}ComponentClause {{", indent_str);
                println!("{}  component_name:", indent_str);
                self.dump_node_impl(*component_name, indent + 2);
                println!("{}  position:", indent_str);
                self.dump_node_impl(*position, indent + 2);
                println!("{}  first_bit:", indent_str);
                self.dump_node_impl(*first_bit, indent + 2);
                println!("{}  last_bit:", indent_str);
                self.dump_node_impl(*last_bit, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::EnumerationRepresentationClause {
                identifier,
                array_aggregate,
            } => {
                println!("{}EnumerationRepresentationClause {{", indent_str);
                println!("{}  identifier:", indent_str);
                self.dump_node_impl(*identifier, indent + 2);
                println!("{}  array_aggregate:", indent_str);
                self.dump_node_impl(*array_aggregate, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ModClause { expression } => {
                println!("{}ModClause {{", indent_str);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::RecordRepresentationClause {
                identifier,
                mod_clause,
                component_clauses,
            } => {
                println!("{}RecordRepresentationClause {{", indent_str);
                println!("{}  identifier:", indent_str);
                self.dump_node_impl(*identifier, indent + 2);
                if !mod_clause.is_empty() {
                    println!("{}  mod_clause:", indent_str);
                    self.dump_node_impl(*mod_clause, indent + 2);
                }
                if !component_clauses.is_empty() {
                    println!("{}  component_clauses: [", indent_str);
                    for clause in component_clauses {
                        self.dump_node_impl(*clause, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::AttributeDefinitionClause {
                name,
                expression,
                chars,
            } => {
                println!("{}AttributeDefinitionClause {{", indent_str);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}  chars: {:?}", indent_str, chars);
                println!("{}}}", indent_str);
            }
            AstNode::Empty => println!("{}Empty", indent_str),
            AstNode::Pragma {
                name,
                argument_associations,
            } => {
                println!("{}Pragma {{", indent_str);
                println!("{}  name: {:?}", indent_str, name);
                if !argument_associations.is_empty() {
                    println!("{}  argument_associations: [", indent_str);
                    for assoc in argument_associations {
                        self.dump_node_impl(*assoc, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::PragmaArgumentAssociation { ident, expression } => {
                println!("{}PragmaArgumentAssociation {{", indent_str);
                println!("{}  ident: {:?}", indent_str, ident);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::Error => println!("{}Error", indent_str),
            AstNode::DefiningCharacterLiteral(c) => println!("{}DefiningCharacterLiteral('{}')", indent_str, c),
            AstNode::DefiningIdentifier(name) => println!("{}DefiningIdentifier({})", indent_str, name),
            AstNode::DefiningOperatorSymbol(op_kind) => println!("{}DefiningOperatorSymbol({:?})", indent_str, op_kind),
            AstNode::ExpandedName => println!("{}ExpandedName", indent_str),
            AstNode::Identifier(name) => println!("{}Identifier({})", indent_str, name),
            AstNode::OperatorSymbol(op_kind) => println!("{}OperatorSymbol({:?})", indent_str, op_kind),
            AstNode::CharacterLiteral(c) => println!("{}CharacterLiteral('{}')", indent_str, c),
            AstNode::OpAdd { left_opnd, right_opnd } => {
                println!("{}OpAdd {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpConcat { left_opnd, right_opnd } => {
                println!("{}OpConcat {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpExpon { left_opnd, right_opnd } => {
                println!("{}OpExpon {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpSubtract { left_opnd, right_opnd } => {
                println!("{}OpSubtract {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpDivide { left_opnd, right_opnd } => {
                println!("{}OpDivide {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpMod { left_opnd, right_opnd } => {
                println!("{}OpMod {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpMultiply { left_opnd, right_opnd } => {
                println!("{}OpMultiply {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpRem { left_opnd, right_opnd } => {
                println!("{}OpRem {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpAnd { left_opnd, right_opnd } => {
                println!("{}OpAnd {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpEq { left_opnd, right_opnd } => {
                println!("{}OpEq {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpGe { left_opnd, right_opnd } => {
                println!("{}OpGe {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpGt { left_opnd, right_opnd } => {
                println!("{}OpGt {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpLe { left_opnd, right_opnd } => {
                println!("{}OpLe {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpLt { left_opnd, right_opnd } => {
                println!("{}OpLt {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpNe { left_opnd, right_opnd } => {
                println!("{}OpNe {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpOr { left_opnd, right_opnd } => {
                println!("{}OpOr {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpXor { left_opnd, right_opnd } => {
                println!("{}OpXor {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpRotateLeft => println!("{}OpRotateLeft", indent_str),
            AstNode::OpRotateRight => println!("{}OpRotateRight", indent_str),
            AstNode::OpShiftLeft => println!("{}OpShiftLeft", indent_str),
            AstNode::OpShiftRight => println!("{}OpShiftRight", indent_str),
            AstNode::OpShiftRightArithmetic => println!("{}OpShiftRightArithmetic", indent_str),
            AstNode::OpAbs { right_opnd } => {
                println!("{}OpAbs {{", indent_str);
                println!("{}  operand:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpMinus { right_opnd } => {
                println!("{}OpMinus {{", indent_str);
                println!("{}  operand:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpNot { right_opnd } => {
                println!("{}OpNot {{", indent_str);
                println!("{}  operand:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OpPlus { right_opnd } => {
                println!("{}OpPlus {{", indent_str);
                println!("{}  operand:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::AttributeReference {
                prefix,
                attribute_name,
                expression,
            } => {
                println!("{}AttributeReference {{", indent_str);
                println!("{}  prefix:", indent_str);
                self.dump_node_impl(*prefix, indent + 2);
                println!("{}  attribute_name: {:?}", indent_str, attribute_name);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::AndThen { left_opnd, right_opnd } => {
                println!("{}AndThen {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ConditionalExpression => println!("{}ConditionalExpression", indent_str),
            AstNode::ExplicitDereference { prefix } => {
                println!("{}ExplicitDereference {{", indent_str);
                println!("{}  prefix:", indent_str);
                self.dump_node_impl(*prefix, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::FunctionCall {
                name,
                parameter_associations,
            } => {
                println!("{}FunctionCall {{", indent_str);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                if !parameter_associations.is_empty() {
                    println!("{}  parameter_associations: [", indent_str);
                    for param in parameter_associations {
                        self.dump_node_impl(*param, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::In { left_opnd, right_opnd } => {
                println!("{}In {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::IndexedComponent { prefix, expressions } => {
                println!("{}IndexedComponent {{", indent_str);
                println!("{}  prefix:", indent_str);
                self.dump_node_impl(*prefix, indent + 2);
                if !expressions.is_empty() {
                    println!("{}  expressions: [", indent_str);
                    for expr in expressions {
                        self.dump_node_impl(*expr, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::IntegerLiteral(val) => println!("{}IntegerLiteral({})", indent_str, val),
            AstNode::NotIn { left_opnd, right_opnd } => {
                println!("{}NotIn {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::Null => println!("{}Null", indent_str),
            AstNode::OrElse { left_opnd, right_opnd } => {
                println!("{}OrElse {{", indent_str);
                println!("{}  left:", indent_str);
                self.dump_node_impl(*left_opnd, indent + 2);
                println!("{}  right:", indent_str);
                self.dump_node_impl(*right_opnd, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ProcedureCallStatement {
                name,
                parameter_associations,
            } => {
                println!("{}ProcedureCallStatement {{", indent_str);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                if !parameter_associations.is_empty() {
                    println!("{}  parameter_associations: [", indent_str);
                    for param in parameter_associations {
                        self.dump_node_impl(*param, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::QualifiedExpression {
                subtype_mark,
                expression,
            } => {
                println!("{}QualifiedExpression {{", indent_str);
                println!("{}  subtype_mark:", indent_str);
                self.dump_node_impl(*subtype_mark, indent + 2);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::RaiseConstraintError => println!("{}RaiseConstraintError", indent_str),
            AstNode::RaiseProgramError => println!("{}RaiseProgramError", indent_str),
            AstNode::RaiseStorageError => println!("{}RaiseStorageError", indent_str),
            AstNode::Aggregate {
                expressions,
                component_associations,
                null_record_present,
            } => {
                println!("{}Aggregate {{", indent_str);
                if !expressions.is_empty() {
                    println!("{}  expressions: [", indent_str);
                    for expr in expressions {
                        self.dump_node_impl(*expr, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !component_associations.is_empty() {
                    println!("{}  component_associations: [", indent_str);
                    for assoc in component_associations {
                        self.dump_node_impl(*assoc, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  null_record_present: {}", indent_str, null_record_present);
                println!("{}}}", indent_str);
            }
            AstNode::Allocator { expression } => {
                println!("{}Allocator {{", indent_str);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ExtensionAggregate {
                ancestor_part,
                expressions,
                component_associations,
                null_record_present,
            } => {
                println!("{}ExtensionAggregate {{", indent_str);
                println!("{}  ancestor_part:", indent_str);
                self.dump_node_impl(*ancestor_part, indent + 2);
                if !expressions.is_empty() {
                    println!("{}  expressions: [", indent_str);
                    for expr in expressions {
                        self.dump_node_impl(*expr, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !component_associations.is_empty() {
                    println!("{}  component_associations: [", indent_str);
                    for assoc in component_associations {
                        self.dump_node_impl(*assoc, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  null_record_present: {}", indent_str, null_record_present);
                println!("{}}}", indent_str);
            }
            AstNode::Range { low_bound, high_bound } => {
                println!("{}Range {{", indent_str);
                println!("{}  low_bound:", indent_str);
                self.dump_node_impl(*low_bound, indent + 2);
                println!("{}  high_bound:", indent_str);
                self.dump_node_impl(*high_bound, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::RealLiteral(val) => println!("{}RealLiteral({})", indent_str, val),
            AstNode::Reference => println!("{}Reference", indent_str),
            AstNode::SelectedComponent { prefix, selector_name } => {
                println!("{}SelectedComponent {{", indent_str);
                println!("{}  prefix:", indent_str);
                self.dump_node_impl(*prefix, indent + 2);
                println!("{}  selector_name:", indent_str);
                self.dump_node_impl(*selector_name, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::Slice { prefix, discrete_range } => {
                println!("{}Slice {{", indent_str);
                println!("{}  prefix:", indent_str);
                self.dump_node_impl(*prefix, indent + 2);
                println!("{}  discrete_range:", indent_str);
                self.dump_node_impl(*discrete_range, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::StringLiteral(val) => println!("{}StringLiteral({})", indent_str, val),
            AstNode::SubprogramInfo => println!("{}SubprogramInfo", indent_str),
            AstNode::TypeConversion => println!("{}TypeConversion", indent_str),
            AstNode::UncheckedExpression => println!("{}UncheckedExpression", indent_str),
            AstNode::UncheckedTypeConversion => println!("{}UncheckedTypeConversion", indent_str),
            AstNode::SubtypeIndication {
                subtype_mark,
                constraint,
            } => {
                println!("{}SubtypeIndication {{", indent_str);
                println!("{}  subtype_mark:", indent_str);
                self.dump_node_impl(*subtype_mark, indent + 2);
                if !constraint.is_empty() {
                    println!("{}  constraint:", indent_str);
                    self.dump_node_impl(*constraint, indent + 2);
                }
                println!("{}}}", indent_str);
            }
            AstNode::ComponentDeclaration {
                defining_identifier,
                component_definition,
                expression,
            } => {
                println!("{}ComponentDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  component_definition:", indent_str);
                self.dump_node_impl(*component_definition, indent + 2);
                if !expression.is_empty() {
                    println!("{}  expression:", indent_str);
                    self.dump_node_impl(*expression, indent + 2);
                }
                println!("{}}}", indent_str);
            }
            AstNode::EntryDeclaration {
                defining_identifier,
                discrete_subtype_definition,
                parameter_specifications,
            } => {
                println!("{}EntryDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                if !discrete_subtype_definition.is_empty() {
                    println!("{}  discrete_subtype_definition:", indent_str);
                    self.dump_node_impl(*discrete_subtype_definition, indent + 2);
                }
                if !parameter_specifications.is_empty() {
                    println!("{}  parameter_specifications: [", indent_str);
                    for param in parameter_specifications {
                        self.dump_node_impl(*param, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::FormalObjectDeclaration {
                defining_identifier,
                mode,
                subtype_mark,
                expression,
            } => {
                println!("{}FormalObjectDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  mode: {:?}", indent_str, mode);
                println!("{}  subtype_mark:", indent_str);
                self.dump_node_impl(*subtype_mark, indent + 2);
                if !expression.is_empty() {
                    println!("{}  expression:", indent_str);
                    self.dump_node_impl(*expression, indent + 2);
                }
                println!("{}}}", indent_str);
            }
            AstNode::FormalTypeDeclaration {
                defining_identifier,
                unknown_discriminants_present,
                discriminant_specifications,
                formal_type_definition,
            } => {
                println!("{}FormalTypeDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!(
                    "{}  unknown_discriminants_present: {}",
                    indent_str, unknown_discriminants_present
                );
                if !discriminant_specifications.is_empty() {
                    println!("{}  discriminant_specifications: [", indent_str);
                    for spec in discriminant_specifications {
                        self.dump_node_impl(*spec, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  formal_type_definition:", indent_str);
                self.dump_node_impl(*formal_type_definition, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::FullTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                type_definition,
            } => {
                println!("{}FullTypeDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                if !discriminant_specifications.is_empty() {
                    println!("{}  discriminant_specifications: [", indent_str);
                    for spec in discriminant_specifications {
                        self.dump_node_impl(*spec, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  type_definition:", indent_str);
                self.dump_node_impl(*type_definition, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::IncompleteTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                unknown_discriminants_present,
            } => {
                println!("{}IncompleteTypeDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                if !discriminant_specifications.is_empty() {
                    println!("{}  discriminant_specifications: [", indent_str);
                    for spec in discriminant_specifications {
                        self.dump_node_impl(*spec, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!(
                    "{}  unknown_discriminants_present: {}",
                    indent_str, unknown_discriminants_present
                );
                println!("{}}}", indent_str);
            }
            AstNode::LoopParameterSpecification {
                defining_identifier,
                discrete_subtype_definition,
                reverse_present,
            } => {
                println!("{}LoopParameterSpecification {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  discrete_subtype_definition:", indent_str);
                self.dump_node_impl(*discrete_subtype_definition, indent + 2);
                println!("{}  reverse_present: {}", indent_str, reverse_present);
                println!("{}}}", indent_str);
            }
            AstNode::ObjectDeclaration {
                defining_identifier,
                object_definition,
                expression,
                aliased_present,
                constant_present,
            } => {
                println!("{}ObjectDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  object_definition:", indent_str);
                self.dump_node_impl(*object_definition, indent + 2);
                if !expression.is_empty() {
                    println!("{}  expression:", indent_str);
                    self.dump_node_impl(*expression, indent + 2);
                }
                println!("{}  aliased_present: {}", indent_str, aliased_present);
                println!("{}  constant_present: {}", indent_str, constant_present);
                println!("{}}}", indent_str);
            }
            AstNode::ProtectedTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                protected_definition,
            } => {
                println!("{}ProtectedTypeDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                if !discriminant_specifications.is_empty() {
                    println!("{}  discriminant_specifications: [", indent_str);
                    for spec in discriminant_specifications {
                        self.dump_node_impl(*spec, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  protected_definition:", indent_str);
                self.dump_node_impl(*protected_definition, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::PrivateExtensionDeclaration {
                defining_identifier,
                discriminant_specifications,
                subtype_indication,
                unknown_discriminants_present,
                abstract_present,
            } => {
                println!("{}PrivateExtensionDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                if !discriminant_specifications.is_empty() {
                    println!("{}  discriminant_specifications: [", indent_str);
                    for spec in discriminant_specifications {
                        self.dump_node_impl(*spec, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  subtype_indication:", indent_str);
                self.dump_node_impl(*subtype_indication, indent + 2);
                println!(
                    "{}  unknown_discriminants_present: {}",
                    indent_str, unknown_discriminants_present
                );
                println!("{}  abstract_present: {}", indent_str, abstract_present);
                println!("{}}}", indent_str);
            }
            AstNode::PrivateTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                unknown_discriminants_present,
                abstract_present,
                tagged_present,
                limited_present,
            } => {
                println!("{}PrivateTypeDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                if !discriminant_specifications.is_empty() {
                    println!("{}  discriminant_specifications: [", indent_str);
                    for spec in discriminant_specifications {
                        self.dump_node_impl(*spec, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!(
                    "{}  unknown_discriminants_present: {}",
                    indent_str, unknown_discriminants_present
                );
                println!("{}  abstract_present: {}", indent_str, abstract_present);
                println!("{}  tagged_present: {}", indent_str, tagged_present);
                println!("{}  limited_present: {}", indent_str, limited_present);
                println!("{}}}", indent_str);
            }
            AstNode::SubtypeDeclaration {
                defining_identifier,
                subtype_indication,
            } => {
                println!("{}SubtypeDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  subtype_indication:", indent_str);
                self.dump_node_impl(*subtype_indication, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::FunctionSpecification {
                defining_unit_name,
                parameter_specifications,
                subtype_mark,
            } => {
                println!("{}FunctionSpecification {{", indent_str);
                println!("{}  defining_unit_name:", indent_str);
                self.dump_node_impl(*defining_unit_name, indent + 2);
                if !parameter_specifications.is_empty() {
                    println!("{}  parameter_specifications: [", indent_str);
                    for param in parameter_specifications {
                        self.dump_node_impl(*param, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  subtype_mark:", indent_str);
                self.dump_node_impl(*subtype_mark, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ProcedureSpecification {
                defining_unit_name,
                parameter_specifications,
            } => {
                println!("{}ProcedureSpecification {{", indent_str);
                println!("{}  defining_unit_name:", indent_str);
                self.dump_node_impl(*defining_unit_name, indent + 2);
                if !parameter_specifications.is_empty() {
                    println!("{}  parameter_specifications: [", indent_str);
                    for param in parameter_specifications {
                        self.dump_node_impl(*param, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::EntryIndexSpecification {
                defining_identifier,
                discrete_subtype_definition,
            } => {
                println!("{}EntryIndexSpecification {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  discrete_subtype_definition:", indent_str);
                self.dump_node_impl(*discrete_subtype_definition, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::FreezeEntity => println!("{}FreezeEntity", indent_str),
            AstNode::AccessFunctionDefinition {
                parameter_specifications,
                subtype_mark,
                protected_present,
            } => {
                println!("{}AccessFunctionDefinition {{", indent_str);
                if !parameter_specifications.is_empty() {
                    println!("{}  parameter_specifications: [", indent_str);
                    for param in parameter_specifications {
                        self.dump_node_impl(*param, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  subtype_mark:", indent_str);
                self.dump_node_impl(*subtype_mark, indent + 2);
                println!("{}  protected_present: {}", indent_str, protected_present);
                println!("{}}}", indent_str);
            }
            AstNode::AccessProcedureDefinition {
                parameter_specifications,
                protected_present,
            } => {
                println!("{}AccessProcedureDefinition {{", indent_str);
                if !parameter_specifications.is_empty() {
                    println!("{}  parameter_specifications: [", indent_str);
                    for param in parameter_specifications {
                        self.dump_node_impl(*param, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  protected_present: {}", indent_str, protected_present);
                println!("{}}}", indent_str);
            }
            AstNode::TaskTypeDeclaration {
                defining_identifier,
                discriminant_specifications,
                task_definition,
            } => {
                println!("{}TaskTypeDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                if !discriminant_specifications.is_empty() {
                    println!("{}  discriminant_specifications: [", indent_str);
                    for spec in discriminant_specifications {
                        self.dump_node_impl(*spec, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  task_definition:", indent_str);
                self.dump_node_impl(*task_definition, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::PackageBodyStub { defining_identifier } => {
                println!("{}PackageBodyStub {{ defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ProtectedBodyStub { defining_identifier } => {
                println!("{}ProtectedBodyStub {{ defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::SubprogramBodyStub { specification } => {
                println!("{}SubprogramBodyStub {{ specification:", indent_str);
                self.dump_node_impl(*specification, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::TaskBodyStub { defining_identifier } => {
                println!("{}TaskBodyStub {{ defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::FunctionInstantiation {
                defining_unit_name,
                name,
                generic_associations,
            } => {
                println!("{}FunctionInstantiation {{", indent_str);
                println!("{}  defining_unit_name:", indent_str);
                self.dump_node_impl(*defining_unit_name, indent + 2);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                if !generic_associations.is_empty() {
                    println!("{}  generic_associations: [", indent_str);
                    for assoc in generic_associations {
                        self.dump_node_impl(*assoc, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::PackageInstantiation {
                defining_unit_name,
                name,
                generic_associations,
            } => {
                println!("{}PackageInstantiation {{", indent_str);
                println!("{}  defining_unit_name:", indent_str);
                self.dump_node_impl(*defining_unit_name, indent + 2);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                if !generic_associations.is_empty() {
                    println!("{}  generic_associations: [", indent_str);
                    for assoc in generic_associations {
                        self.dump_node_impl(*assoc, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::ProcedureInstantiation {
                defining_unit_name,
                name,
                generic_associations,
            } => {
                println!("{}ProcedureInstantiation {{", indent_str);
                println!("{}  defining_unit_name:", indent_str);
                self.dump_node_impl(*defining_unit_name, indent + 2);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                if !generic_associations.is_empty() {
                    println!("{}  generic_associations: [", indent_str);
                    for assoc in generic_associations {
                        self.dump_node_impl(*assoc, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::PackageBody {
                defining_unit_name,
                declarations,
                handled_statement_sequence,
                bad_is_detected,
            } => {
                println!("{}PackageBody {{", indent_str);
                println!("{}  defining_unit_name:", indent_str);
                self.dump_node_impl(*defining_unit_name, indent + 2);
                if !declarations.is_empty() {
                    println!("{}  declarations: [", indent_str);
                    for decl in declarations {
                        self.dump_node_impl(*decl, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  handled_statement_sequence:", indent_str);
                self.dump_node_impl(*handled_statement_sequence, indent + 2);
                println!("{}  bad_is_detected: {}", indent_str, bad_is_detected);
                println!("{}}}", indent_str);
            }
            AstNode::SubprogramBody {
                specification,
                declarations,
                handled_statement_sequence,
                bad_is_detected,
            } => {
                println!("{}SubprogramBody {{", indent_str);
                println!("{}  specification:", indent_str);
                self.dump_node_impl(*specification, indent + 2);
                if !declarations.is_empty() {
                    println!("{}  declarations: [", indent_str);
                    for decl in declarations {
                        self.dump_node_impl(*decl, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  handled_statement_sequence:", indent_str);
                self.dump_node_impl(*handled_statement_sequence, indent + 2);
                println!("{}  bad_is_detected: {}", indent_str, bad_is_detected);
                println!("{}}}", indent_str);
            }
            AstNode::ProtectedBody {
                defining_identifier,
                declarations,
            } => {
                println!("{}ProtectedBody {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                if !declarations.is_empty() {
                    println!("{}  declarations: [", indent_str);
                    for d in declarations {
                        self.dump_node_impl(*d, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::TaskBody {
                defining_identifier,
                declarations,
                handled_statement_sequence,
                bad_is_detected,
            } => {
                println!("{}TaskBody {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                if !declarations.is_empty() {
                    println!("{}  declarations: [", indent_str);
                    for d in declarations {
                        self.dump_node_impl(*d, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  handled_statement_sequence:", indent_str);
                self.dump_node_impl(*handled_statement_sequence, indent + 2);
                println!("{}  bad_is_detected: {}", indent_str, bad_is_detected);
                println!("{}}}", indent_str);
            }
            AstNode::ImplicitLabelDeclaration => println!("{}ImplicitLabelDeclaration", indent_str),
            AstNode::PackageDeclaration { specification } => {
                println!("{}PackageDeclaration {{", indent_str);
                println!("{}  specification:", indent_str);
                self.dump_node_impl(*specification, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::SingleTaskDeclaration {
                defining_identifier,
                task_definition,
            } => {
                println!("{}SingleTaskDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  task_definition:", indent_str);
                self.dump_node_impl(*task_definition, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::SubprogramDeclaration { specification } => {
                println!("{}SubprogramDeclaration {{", indent_str);
                println!("{}  specification:", indent_str);
                self.dump_node_impl(*specification, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::UsePackageClause { names } => {
                println!("{}UsePackageClause {{", indent_str);
                if !names.is_empty() {
                    println!("{}  names: [", indent_str);
                    for n in names {
                        self.dump_node_impl(*n, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::GenericPackageDeclaration {
                specification,
                generic_formal_declarations,
            } => {
                println!("{}GenericPackageDeclaration {{", indent_str);
                println!("{}  specification:", indent_str);
                self.dump_node_impl(*specification, indent + 2);
                if !generic_formal_declarations.is_empty() {
                    println!("{}  generic_formal_declarations: [", indent_str);
                    for decl in generic_formal_declarations {
                        self.dump_node_impl(*decl, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::GenericSubprogramDeclaration {
                specification,
                generic_formal_declarations,
            } => {
                println!("{}GenericSubprogramDeclaration {{", indent_str);
                println!("{}  specification:", indent_str);
                self.dump_node_impl(*specification, indent + 2);
                if !generic_formal_declarations.is_empty() {
                    println!("{}  generic_formal_declarations: [", indent_str);
                    for decl in generic_formal_declarations {
                        self.dump_node_impl(*decl, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::ConstrainedArrayDefinition {
                discrete_subtype_definitions,
                component_definition,
            } => {
                println!("{}ConstrainedArrayDefinition {{", indent_str);
                if !discrete_subtype_definitions.is_empty() {
                    println!("{}  discrete_subtype_definitions: [", indent_str);
                    for def in discrete_subtype_definitions {
                        self.dump_node_impl(*def, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  component_definition:", indent_str);
                self.dump_node_impl(*component_definition, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::UnconstrainedArrayDefinition {
                subtype_marks,
                component_definition,
            } => {
                println!("{}UnconstrainedArrayDefinition {{", indent_str);
                if !subtype_marks.is_empty() {
                    println!("{}  subtype_marks: [", indent_str);
                    for mark in subtype_marks {
                        self.dump_node_impl(*mark, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  component_definition:", indent_str);
                self.dump_node_impl(*component_definition, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ExceptionRenamingDeclaration {
                defining_identifier,
                name,
            } => {
                println!("{}ExceptionRenamingDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ObjectRenamingDeclaration {
                defining_identifier,
                subtype_mark,
                name,
            } => {
                println!("{}ObjectRenamingDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  subtype_mark:", indent_str);
                self.dump_node_impl(*subtype_mark, indent + 2);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::PackageRenamingDeclaration {
                defining_unit_name,
                name,
            } => {
                println!("{}PackageRenamingDeclaration {{", indent_str);
                println!("{}  defining_unit_name:", indent_str);
                self.dump_node_impl(*defining_unit_name, indent + 2);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::SubprogramRenamingDeclaration { name, specification } => {
                println!("{}SubprogramRenamingDeclaration {{", indent_str);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}  specification:", indent_str);
                self.dump_node_impl(*specification, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::GenericFunctionRenamingDeclaration {
                defining_unit_name,
                name,
            } => {
                println!("{}GenericFunctionRenamingDeclaration {{", indent_str);
                println!("{}  defining_unit_name:", indent_str);
                self.dump_node_impl(*defining_unit_name, indent + 2);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::GenericPackageRenamingDeclaration {
                defining_unit_name,
                name,
            } => {
                println!("{}GenericPackageRenamingDeclaration {{", indent_str);
                println!("{}  defining_unit_name:", indent_str);
                self.dump_node_impl(*defining_unit_name, indent + 2);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::GenericProcedureRenamingDeclaration {
                defining_unit_name,
                name,
            } => {
                println!("{}GenericProcedureRenamingDeclaration {{", indent_str);
                println!("{}  defining_unit_name:", indent_str);
                self.dump_node_impl(*defining_unit_name, indent + 2);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::AbortStatement { names } => {
                println!("{}AbortStatement {{", indent_str);
                if !names.is_empty() {
                    println!("{}  names: [", indent_str);
                    for n in names {
                        self.dump_node_impl(*n, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::AcceptStatement {
                entry_direct_name,
                parameter_specifications,
                entry_index,
                handled_statement_sequence,
            } => {
                println!("{}AcceptStatement {{", indent_str);
                println!("{}  entry_direct_name:", indent_str);
                self.dump_node_impl(*entry_direct_name, indent + 2);
                if !parameter_specifications.is_empty() {
                    println!("{}  parameter_specifications: [", indent_str);
                    for p in parameter_specifications {
                        self.dump_node_impl(*p, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !entry_index.is_empty() {
                    println!("{}  entry_index:", indent_str);
                    self.dump_node_impl(*entry_index, indent + 2);
                }
                println!("{}  handled_statement_sequence:", indent_str);
                self.dump_node_impl(*handled_statement_sequence, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::AssignmentStatement { name, expression } => {
                println!("{}AssignmentStatement {{", indent_str);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::AsynchronousSelect {
                triggering_alternative,
                abortable_part,
            } => {
                println!("{}AsynchronousSelect {{", indent_str);
                println!("{}  triggering_alternative:", indent_str);
                self.dump_node_impl(*triggering_alternative, indent + 2);
                println!("{}  abortable_part:", indent_str);
                self.dump_node_impl(*abortable_part, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::BlockStatement {
                identifier,
                declarations,
                handled_statement_sequence,
                has_created_identifier,
                bad_is_detected,
            } => {
                println!("{}BlockStatement {{", indent_str);
                println!("{}  identifier:", indent_str);
                self.dump_node_impl(*identifier, indent + 2);
                if !declarations.is_empty() {
                    println!("{}  declarations: [", indent_str);
                    for d in declarations {
                        self.dump_node_impl(*d, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  handled_statement_sequence:", indent_str);
                self.dump_node_impl(*handled_statement_sequence, indent + 2);
                println!("{}  has_created_identifier: {}", indent_str, has_created_identifier);
                println!("{}  bad_is_detected: {}", indent_str, bad_is_detected);
                println!("{}}}", indent_str);
            }
            AstNode::CaseStatement {
                expression,
                alternatives,
            } => {
                println!("{}CaseStatement {{", indent_str);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                if !alternatives.is_empty() {
                    println!("{}  alternatives: [", indent_str);
                    for alt in alternatives {
                        self.dump_node_impl(*alt, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::CodeStatement { expression } => {
                println!("{}CodeStatement {{", indent_str);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ConditionalEntryCall {
                entry_call_alternative,
                else_statements,
            } => {
                println!("{}ConditionalEntryCall {{", indent_str);
                println!("{}  entry_call_alternative:", indent_str);
                self.dump_node_impl(*entry_call_alternative, indent + 2);
                if !else_statements.is_empty() {
                    println!("{}  else_statements: [", indent_str);
                    for s in else_statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::DelayRelativeStatement { expression } => {
                println!("{}DelayRelativeStatement {{", indent_str);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::DelayUntilStatement { expression } => {
                println!("{}DelayUntilStatement {{", indent_str);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::EntryCallStatement => println!("{}EntryCallStatement", indent_str),
            AstNode::FreeStatement => println!("{}FreeStatement", indent_str),
            AstNode::GotoStatement { name } => {
                println!("{}GotoStatement {{", indent_str);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::LoopStatement {
                identifier,
                iteration_scheme,
                statements,
                has_created_identifier,
            } => {
                println!("{}LoopStatement {{", indent_str);
                println!("{}  identifier:", indent_str);
                self.dump_node_impl(*identifier, indent + 2);
                if !iteration_scheme.is_empty() {
                    println!("{}  iteration_scheme:", indent_str);
                    self.dump_node_impl(*iteration_scheme, indent + 2);
                }
                if !statements.is_empty() {
                    println!("{}  statements: [", indent_str);
                    for s in statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  has_created_identifier: {}", indent_str, has_created_identifier);
                println!("{}}}", indent_str);
            }
            AstNode::NullStatement => println!("{}NullStatement", indent_str),
            AstNode::RaiseStatement { name } => {
                println!("{}RaiseStatement {{", indent_str);
                if !name.is_empty() {
                    println!("{}  name:", indent_str);
                    self.dump_node_impl(*name, indent + 2);
                }
                println!("{}}}", indent_str);
            }
            AstNode::RequeueStatement { name, abort_present } => {
                println!("{}RequeueStatement {{", indent_str);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}  abort_present: {}", indent_str, abort_present);
                println!("{}}}", indent_str);
            }
            AstNode::ReturnStatement { expression } => {
                println!("{}ReturnStatement {{", indent_str);
                if !expression.is_empty() {
                    println!("{}  expression:", indent_str);
                    self.dump_node_impl(*expression, indent + 2);
                }
                println!("{}}}", indent_str);
            }
            AstNode::SelectiveAccept {
                selective_alternatives,
                else_statements,
            } => {
                println!("{}SelectiveAccept {{", indent_str);
                if !selective_alternatives.is_empty() {
                    println!("{}  selective_alternatives: [", indent_str);
                    for alt in selective_alternatives {
                        self.dump_node_impl(*alt, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !else_statements.is_empty() {
                    println!("{}  else_statements: [", indent_str);
                    for s in else_statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::TimedEntryCall {
                entry_call_alternative,
                delay_alternative,
            } => {
                println!("{}TimedEntryCall {{", indent_str);
                println!("{}  entry_call_alternative:", indent_str);
                self.dump_node_impl(*entry_call_alternative, indent + 2);
                println!("{}  delay_alternative:", indent_str);
                self.dump_node_impl(*delay_alternative, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ExitStatement { name, condition } => {
                println!("{}ExitStatement {{", indent_str);
                if !name.is_empty() {
                    println!("{}  name:", indent_str);
                    self.dump_node_impl(*name, indent + 2);
                }
                if !condition.is_empty() {
                    println!("{}  condition:", indent_str);
                    self.dump_node_impl(*condition, indent + 2);
                }
                println!("{}}}", indent_str);
            }
            AstNode::IfStatement {
                condition,
                then_statements,
                elsif_parts,
                else_statements,
            } => {
                println!("{}IfStatement {{", indent_str);
                println!("{}  condition:", indent_str);
                self.dump_node_impl(*condition, indent + 2);
                if !then_statements.is_empty() {
                    println!("{}  then_statements: [", indent_str);
                    for s in then_statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !elsif_parts.is_empty() {
                    println!("{}  elsif_parts: [", indent_str);
                    for p in elsif_parts {
                        self.dump_node_impl(*p, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !else_statements.is_empty() {
                    println!("{}  else_statements: [", indent_str);
                    for s in else_statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::AcceptAlternative {
                accept_statement,
                statements,
                condition,
            } => {
                println!("{}AcceptAlternative {{", indent_str);
                println!("{}  accept_statement:", indent_str);
                self.dump_node_impl(*accept_statement, indent + 2);
                if !statements.is_empty() {
                    println!("{}  statements: [", indent_str);
                    for s in statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !condition.is_empty() {
                    println!("{}  condition:", indent_str);
                    self.dump_node_impl(*condition, indent + 2);
                }
                println!("{}}}", indent_str);
            }
            AstNode::DelayAlternative {
                delay_statement,
                statements,
                condition,
            } => {
                println!("{}DelayAlternative {{", indent_str);
                println!("{}  delay_statement:", indent_str);
                self.dump_node_impl(*delay_statement, indent + 2);
                if !statements.is_empty() {
                    println!("{}  statements: [", indent_str);
                    for s in statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !condition.is_empty() {
                    println!("{}  condition:", indent_str);
                    self.dump_node_impl(*condition, indent + 2);
                }
                println!("{}}}", indent_str);
            }
            AstNode::ElsifPart {
                condition,
                then_statements,
            } => {
                println!("{}ElsifPart {{", indent_str);
                println!("{}  condition:", indent_str);
                self.dump_node_impl(*condition, indent + 2);
                if !then_statements.is_empty() {
                    println!("{}  then_statements: [", indent_str);
                    for s in then_statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::EntryBodyFormalPart {
                entry_index_specification,
                parameter_specifications,
                condition,
            } => {
                println!("{}EntryBodyFormalPart {{", indent_str);
                if !entry_index_specification.is_empty() {
                    println!("{}  entry_index_specification:", indent_str);
                    self.dump_node_impl(*entry_index_specification, indent + 2);
                }
                if !parameter_specifications.is_empty() {
                    println!("{}  parameter_specifications: [", indent_str);
                    for p in parameter_specifications {
                        self.dump_node_impl(*p, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !condition.is_empty() {
                    println!("{}  condition:", indent_str);
                    self.dump_node_impl(*condition, indent + 2);
                }
                println!("{}}}", indent_str);
            }
            AstNode::IterationScheme {
                condition,
                loop_parameter_specification,
            } => {
                println!("{}IterationScheme {{", indent_str);
                if !condition.is_empty() {
                    println!("{}  condition:", indent_str);
                    self.dump_node_impl(*condition, indent + 2);
                }
                if !loop_parameter_specification.is_empty() {
                    println!("{}  loop_parameter_specification:", indent_str);
                    self.dump_node_impl(*loop_parameter_specification, indent + 2);
                }
                println!("{}}}", indent_str);
            }
            AstNode::TerminateAlternative { condition } => {
                println!("{}TerminateAlternative {{", indent_str);
                if !condition.is_empty() {
                    println!("{}  condition:", indent_str);
                    self.dump_node_impl(*condition, indent + 2);
                }
                println!("{}}}", indent_str);
            }
            AstNode::AbortablePart { statements } => {
                println!("{}AbortablePart {{", indent_str);
                if !statements.is_empty() {
                    println!("{}  statements: [", indent_str);
                    for s in statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::AbstractSubprogramDeclaration { specification } => {
                println!("{}AbstractSubprogramDeclaration {{", indent_str);
                println!("{}  specification:", indent_str);
                self.dump_node_impl(*specification, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::AccessDefinition { subtype_mark } => {
                println!("{}AccessDefinition {{", indent_str);
                println!("{}  subtype_mark:", indent_str);
                self.dump_node_impl(*subtype_mark, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::AccessToObjectDefinition {
                subtype_indication,
                all_present,
                constant_present,
            } => {
                println!("{}AccessToObjectDefinition {{", indent_str);
                println!("{}  subtype_indication:", indent_str);
                self.dump_node_impl(*subtype_indication, indent + 2);
                println!("{}  all_present: {}", indent_str, all_present);
                println!("{}  constant_present: {}", indent_str, constant_present);
                println!("{}}}", indent_str);
            }
            AstNode::CaseStatementAlternative {
                discrete_choices,
                statements,
            } => {
                println!("{}CaseStatementAlternative {{", indent_str);
                if !discrete_choices.is_empty() {
                    println!("{}  discrete_choices: [", indent_str);
                    for c in discrete_choices {
                        self.dump_node_impl(*c, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !statements.is_empty() {
                    println!("{}  statements: [", indent_str);
                    for s in statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::CompilationUnit {
                context_items,
                unit,
                aux_decls_node,
                private_present,
            } => {
                println!("{}CompilationUnit {{", indent_str);
                if !context_items.is_empty() {
                    println!("{}  context_items: [", indent_str);
                    for item in context_items {
                        self.dump_node_impl(*item, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  unit:", indent_str);
                self.dump_node_impl(*unit, indent + 2);
                if !aux_decls_node.is_empty() {
                    println!("{}  aux_decls_node:", indent_str);
                    self.dump_node_impl(*aux_decls_node, indent + 2);
                }
                println!("{}  private_present: {}", indent_str, private_present);
                println!("{}}}", indent_str);
            }
            AstNode::CompilationUnitAux => println!("{}CompilationUnitAux", indent_str),
            AstNode::ComponentAssociation { choices, expression } => {
                println!("{}ComponentAssociation {{", indent_str);
                if !choices.is_empty() {
                    println!("{}  choices: [", indent_str);
                    for c in choices {
                        self.dump_node_impl(*c, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ComponentDefinition {
                subtype_indication,
                aliased_present,
            } => {
                println!("{}ComponentDefinition {{", indent_str);
                println!("{}  subtype_indication:", indent_str);
                self.dump_node_impl(*subtype_indication, indent + 2);
                println!("{}  aliased_present: {}", indent_str, aliased_present);
                println!("{}}}", indent_str);
            }
            AstNode::ComponentList {
                component_items,
                variant_part,
                null_present,
            } => {
                println!("{}ComponentList {{", indent_str);
                if !component_items.is_empty() {
                    println!("{}  component_items: [", indent_str);
                    for item in component_items {
                        self.dump_node_impl(*item, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !variant_part.is_empty() {
                    println!("{}  variant_part:", indent_str);
                    self.dump_node_impl(*variant_part, indent + 2);
                }
                println!("{}  null_present: {}", indent_str, null_present);
                println!("{}}}", indent_str);
            }
            AstNode::DerivedTypeDefinition {
                subtype_indication,
                record_extension_part,
                abstract_present,
            } => {
                println!("{}DerivedTypeDefinition {{", indent_str);
                println!("{}  subtype_indication:", indent_str);
                self.dump_node_impl(*subtype_indication, indent + 2);
                if !record_extension_part.is_empty() {
                    println!("{}  record_extension_part:", indent_str);
                    self.dump_node_impl(*record_extension_part, indent + 2);
                }
                println!("{}  abstract_present: {}", indent_str, abstract_present);
                println!("{}}}", indent_str);
            }
            AstNode::DecimalFixedPointDefinition {
                delta_expression,
                digits_expression,
                real_range_specification,
            } => {
                println!("{}DecimalFixedPointDefinition {{", indent_str);
                println!("{}  delta_expression:", indent_str);
                self.dump_node_impl(*delta_expression, indent + 2);
                println!("{}  digits_expression:", indent_str);
                self.dump_node_impl(*digits_expression, indent + 2);
                println!("{}  real_range_specification:", indent_str);
                self.dump_node_impl(*real_range_specification, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::DefiningProgramUnitName {
                name,
                defining_identifier,
            } => {
                println!("{}DefiningProgramUnitName {{", indent_str);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::DeltaConstraint {
                delta_expression,
                range_constraint,
            } => {
                println!("{}DeltaConstraint {{", indent_str);
                println!("{}  delta_expression:", indent_str);
                self.dump_node_impl(*delta_expression, indent + 2);
                println!("{}  range_constraint:", indent_str);
                self.dump_node_impl(*range_constraint, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::Designator { name, identifier } => {
                println!("{}Designator {{", indent_str);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}  identifier:", indent_str);
                self.dump_node_impl(*identifier, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::DigitsConstraint {
                digits_expression,
                range_constraint,
            } => {
                println!("{}DigitsConstraint {{", indent_str);
                println!("{}  digits_expression:", indent_str);
                self.dump_node_impl(*digits_expression, indent + 2);
                println!("{}  range_constraint:", indent_str);
                self.dump_node_impl(*range_constraint, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::DiscriminantAssociation {
                selector_names,
                expression,
            } => {
                println!("{}DiscriminantAssociation {{", indent_str);
                if !selector_names.is_empty() {
                    println!("{}  selector_names: [", indent_str);
                    for n in selector_names {
                        self.dump_node_impl(*n, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::DiscriminantSpecification {
                defining_identifier,
                discriminant_type,
                expression,
            } => {
                println!("{}DiscriminantSpecification {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  discriminant_type:", indent_str);
                self.dump_node_impl(*discriminant_type, indent + 2);
                if !expression.is_empty() {
                    println!("{}  expression:", indent_str);
                    self.dump_node_impl(*expression, indent + 2);
                }
                println!("{}}}", indent_str);
            }
            AstNode::EnumerationTypeDefinition { literals } => {
                println!("{}EnumerationTypeDefinition {{", indent_str);
                if !literals.is_empty() {
                    println!("{}  literals: [", indent_str);
                    for lit in literals {
                        self.dump_node_impl(*lit, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::EntryBody {
                defining_identifier,
                entry_body_formal_part,
                condition,
                declarations,
                handled_statement_sequence,
                bad_is_detected,
            } => {
                println!("{}EntryBody {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  entry_body_formal_part:", indent_str);
                self.dump_node_impl(*entry_body_formal_part, indent + 2);
                if !condition.is_empty() {
                    println!("{}  condition:", indent_str);
                    self.dump_node_impl(*condition, indent + 2);
                }
                if !declarations.is_empty() {
                    println!("{}  declarations: [", indent_str);
                    for d in declarations {
                        self.dump_node_impl(*d, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  handled_statement_sequence:", indent_str);
                self.dump_node_impl(*handled_statement_sequence, indent + 2);
                println!("{}  bad_is_detected: {}", indent_str, bad_is_detected);
                println!("{}}}", indent_str);
            }
            AstNode::EntryCallAlternative {
                entry_call_statement,
                statements,
            } => {
                println!("{}EntryCallAlternative {{", indent_str);
                println!("{}  entry_call_statement:", indent_str);
                self.dump_node_impl(*entry_call_statement, indent + 2);
                if !statements.is_empty() {
                    println!("{}  statements: [", indent_str);
                    for s in statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::ExceptionDeclaration { defining_identifier } => {
                println!("{}ExceptionDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ExceptionHandler {
                exception_choices,
                choice_parameter,
                statements,
            } => {
                println!("{}ExceptionHandler {{", indent_str);
                if !exception_choices.is_empty() {
                    println!("{}  exception_choices: [", indent_str);
                    for c in exception_choices {
                        self.dump_node_impl(*c, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !choice_parameter.is_empty() {
                    println!("{}  choice_parameter:", indent_str);
                    self.dump_node_impl(*choice_parameter, indent + 2);
                }
                if !statements.is_empty() {
                    println!("{}  statements: [", indent_str);
                    for s in statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::FloatingPointDefinition {
                digits_expression,
                real_range_specification,
            } => {
                println!("{}FloatingPointDefinition {{", indent_str);
                println!("{}  digits_expression:", indent_str);
                self.dump_node_impl(*digits_expression, indent + 2);
                println!("{}  real_range_specification:", indent_str);
                self.dump_node_impl(*real_range_specification, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::FormalSubprogramDeclaration {
                specification,
                default_name,
                box_present,
            } => {
                println!("{}FormalSubprogramDeclaration {{", indent_str);
                println!("{}  specification:", indent_str);
                self.dump_node_impl(*specification, indent + 2);
                if !default_name.is_empty() {
                    println!("{}  default_name:", indent_str);
                    self.dump_node_impl(*default_name, indent + 2);
                }
                println!("{}  box_present: {}", indent_str, box_present);
                println!("{}}}", indent_str);
            }
            AstNode::FormalDecimalFixedPointDefinition => println!("{}FormalDecimalFixedPointDefinition", indent_str),
            AstNode::FormalDerivedTypeDefinition {
                subtype_mark,
                abstract_present,
                private_present,
            } => {
                println!("{}FormalDerivedTypeDefinition {{", indent_str);
                println!("{}  subtype_mark:", indent_str);
                self.dump_node_impl(*subtype_mark, indent + 2);
                println!("{}  abstract_present: {}", indent_str, abstract_present);
                println!("{}  private_present: {}", indent_str, private_present);
                println!("{}}}", indent_str);
            }
            AstNode::FormalDiscreteTypeDefinition => println!("{}FormalDiscreteTypeDefinition", indent_str),
            AstNode::FormalFloatingPointDefinition => println!("{}FormalFloatingPointDefinition", indent_str),
            AstNode::FormalModularTypeDefinition => println!("{}FormalModularTypeDefinition", indent_str),
            AstNode::FormalOrdinaryFixedPointDefinition => println!("{}FormalOrdinaryFixedPointDefinition", indent_str),
            AstNode::FormalPackageDeclaration {
                defining_identifier,
                name,
                generic_associations,
                box_present,
            } => {
                println!("{}FormalPackageDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                if !generic_associations.is_empty() {
                    println!("{}  generic_associations: [", indent_str);
                    for assoc in generic_associations {
                        self.dump_node_impl(*assoc, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  box_present: {}", indent_str, box_present);
                println!("{}}}", indent_str);
            }
            AstNode::FormalPrivateTypeDefinition {
                abstract_present,
                tagged_present,
                limited_present,
            } => {
                println!("{}FormalPrivateTypeDefinition {{", indent_str);
                println!("{}  abstract_present: {}", indent_str, abstract_present);
                println!("{}  tagged_present: {}", indent_str, tagged_present);
                println!("{}  limited_present: {}", indent_str, limited_present);
                println!("{}}}", indent_str);
            }
            AstNode::FormalSignedIntegerTypeDefinition => println!("{}FormalSignedIntegerTypeDefinition", indent_str),
            AstNode::GenericAssociation {
                selector_name,
                explicit_generic_actual_parameter,
            } => {
                println!("{}GenericAssociation {{", indent_str);
                if !selector_name.is_empty() {
                    println!("{}  selector_name:", indent_str);
                    self.dump_node_impl(*selector_name, indent + 2);
                }
                println!("{}  explicit_generic_actual_parameter:", indent_str);
                self.dump_node_impl(*explicit_generic_actual_parameter, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::HandledSequenceOfStatements {
                statements,
                exception_handlers,
            } => {
                println!("{}HandledSequenceOfStatements {{", indent_str);
                if !statements.is_empty() {
                    println!("{}  statements: [", indent_str);
                    for s in statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !exception_handlers.is_empty() {
                    println!("{}  exception_handlers: [", indent_str);
                    for h in exception_handlers {
                        self.dump_node_impl(*h, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::IndexOrDiscriminantConstraint { constraints } => {
                println!("{}IndexOrDiscriminantConstraint {{", indent_str);
                if !constraints.is_empty() {
                    println!("{}  constraints: [", indent_str);
                    for c in constraints {
                        self.dump_node_impl(*c, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::ItypeReference => println!("{}ItypeReference", indent_str),
            AstNode::Label { identifier } => {
                println!("{}Label {{", indent_str);
                println!("{}  identifier:", indent_str);
                self.dump_node_impl(*identifier, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ModularTypeDefinition { expression } => {
                println!("{}ModularTypeDefinition {{", indent_str);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::NumberDeclaration {
                defining_identifier,
                expression,
            } => {
                println!("{}NumberDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  expression:", indent_str);
                self.dump_node_impl(*expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OrdinaryFixedPointDefinition {
                delta_expression,
                real_range_specification,
            } => {
                println!("{}OrdinaryFixedPointDefinition {{", indent_str);
                println!("{}  delta_expression:", indent_str);
                self.dump_node_impl(*delta_expression, indent + 2);
                println!("{}  real_range_specification:", indent_str);
                self.dump_node_impl(*real_range_specification, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::OthersChoice => println!("{}OthersChoice", indent_str),
            AstNode::PackageSpecification {
                defining_unit_name,
                visible_declarations,
                private_declarations,
            } => {
                println!("{}PackageSpecification {{", indent_str);
                println!("{}  defining_unit_name:", indent_str);
                self.dump_node_impl(*defining_unit_name, indent + 2);
                if !visible_declarations.is_empty() {
                    println!("{}  visible_declarations: [", indent_str);
                    for d in visible_declarations {
                        self.dump_node_impl(*d, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !private_declarations.is_empty() {
                    println!("{}  private_declarations: [", indent_str);
                    for d in private_declarations {
                        self.dump_node_impl(*d, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::ParameterAssociation {
                selector_name,
                explicit_actual_parameter,
            } => {
                println!("{}ParameterAssociation {{", indent_str);
                if !selector_name.is_empty() {
                    println!("{}  selector_name:", indent_str);
                    self.dump_node_impl(*selector_name, indent + 2);
                }
                println!("{}  explicit_actual_parameter:", indent_str);
                self.dump_node_impl(*explicit_actual_parameter, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::ParameterSpecification {
                defining_identifer,
                parameter_type,
                mode,
                expression,
            } => {
                println!("{}ParameterSpecification {{", indent_str);
                println!("{}  defining_identifer:", indent_str);
                self.dump_node_impl(*defining_identifer, indent + 2);
                println!("{}  parameter_type:", indent_str);
                self.dump_node_impl(*parameter_type, indent + 2);
                println!("{}  mode: {:?}", indent_str, mode);
                if !expression.is_empty() {
                    println!("{}  expression:", indent_str);
                    self.dump_node_impl(*expression, indent + 2);
                }
                println!("{}}}", indent_str);
            }
            AstNode::ProtectedDefinition {
                visible_declarations,
                private_declarations,
            } => {
                println!("{}ProtectedDefinition {{", indent_str);
                if !visible_declarations.is_empty() {
                    println!("{}  visible_declarations: [", indent_str);
                    for d in visible_declarations {
                        self.dump_node_impl(*d, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !private_declarations.is_empty() {
                    println!("{}  private_declarations: [", indent_str);
                    for d in private_declarations {
                        self.dump_node_impl(*d, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::RangeConstraint { range_expression } => {
                println!("{}RangeConstraint {{", indent_str);
                println!("{}  range_expression:", indent_str);
                self.dump_node_impl(*range_expression, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::RealRangeSpecification { low_bound, high_bound } => {
                println!("{}RealRangeSpecification {{", indent_str);
                println!("{}  low_bound:", indent_str);
                self.dump_node_impl(*low_bound, indent + 2);
                println!("{}  high_bound:", indent_str);
                self.dump_node_impl(*high_bound, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::RecordDefinition {
                component_list,
                null_present,
                abstract_present,
                tagged_present,
                limited_present,
            } => {
                println!("{}RecordDefinition {{", indent_str);
                println!("{}  component_list:", indent_str);
                self.dump_node_impl(*component_list, indent + 2);
                println!("{}  null_present: {}", indent_str, null_present);
                println!("{}  abstract_present: {}", indent_str, abstract_present);
                println!("{}  tagged_present: {}", indent_str, tagged_present);
                println!("{}  limited_present: {}", indent_str, limited_present);
                println!("{}}}", indent_str);
            }
            AstNode::SignedIntegerTypeDefinition { low_bound, high_bound } => {
                println!("{}SignedIntegerTypeDefinition {{", indent_str);
                println!("{}  low_bound:", indent_str);
                self.dump_node_impl(*low_bound, indent + 2);
                println!("{}  high_bound:", indent_str);
                self.dump_node_impl(*high_bound, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::SingleProtectedDeclaration {
                defining_identifier,
                protected_definition,
            } => {
                println!("{}SingleProtectedDeclaration {{", indent_str);
                println!("{}  defining_identifier:", indent_str);
                self.dump_node_impl(*defining_identifier, indent + 2);
                println!("{}  protected_definition:", indent_str);
                self.dump_node_impl(*protected_definition, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::Subunit { name, proper_body } => {
                println!("{}Subunit {{", indent_str);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}  proper_body:", indent_str);
                self.dump_node_impl(*proper_body, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::TaskDefinition {
                visible_declarations,
                private_declarations,
            } => {
                println!("{}TaskDefinition {{", indent_str);
                if !visible_declarations.is_empty() {
                    println!("{}  visible_declarations: [", indent_str);
                    for d in visible_declarations {
                        self.dump_node_impl(*d, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                if !private_declarations.is_empty() {
                    println!("{}  private_declarations: [", indent_str);
                    for d in private_declarations {
                        self.dump_node_impl(*d, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::TriggeringAlternative {
                triggering_statement,
                statements,
            } => {
                println!("{}TriggeringAlternative {{", indent_str);
                println!("{}  triggering_statement:", indent_str);
                self.dump_node_impl(*triggering_statement, indent + 2);
                if !statements.is_empty() {
                    println!("{}  statements: [", indent_str);
                    for s in statements {
                        self.dump_node_impl(*s, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::UseTypeClause { subtype_marks } => {
                println!("{}UseTypeClause {{", indent_str);
                if !subtype_marks.is_empty() {
                    println!("{}  subtype_marks: [", indent_str);
                    for mark in subtype_marks {
                        self.dump_node_impl(*mark, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::ValidateUncheckedConversion => println!("{}ValidateUncheckedConversion", indent_str),
            AstNode::Variant {
                discrete_choices,
                component_list,
            } => {
                println!("{}Variant {{", indent_str);
                if !discrete_choices.is_empty() {
                    println!("{}  discrete_choices: [", indent_str);
                    for c in discrete_choices {
                        self.dump_node_impl(*c, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}  component_list:", indent_str);
                self.dump_node_impl(*component_list, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::VariantPart { name, variants } => {
                println!("{}VariantPart {{", indent_str);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                if !variants.is_empty() {
                    println!("{}  variants: [", indent_str);
                    for v in variants {
                        self.dump_node_impl(*v, indent + 2);
                    }
                    println!("{}  ]", indent_str);
                }
                println!("{}}}", indent_str);
            }
            AstNode::WithClause { name } => {
                println!("{}WithClause {{", indent_str);
                println!("{}  name:", indent_str);
                self.dump_node_impl(*name, indent + 2);
                println!("{}}}", indent_str);
            }
            AstNode::WithTypeClause => println!("{}WithTypeClause", indent_str),
            AstNode::UnusedAtEnd => println!("{}UnusedAtEnd", indent_str),
        }
    }
}
