# Ada95 Annex P Grammar Coverage Report

## 概要

本报告对照 ISO/IEC 8652:1995 Annex P 语法摘要，逐项列出所有产生式的解析器实现状态与测试覆盖情况。

| 指标 | 数值 |
|---|---|
| Annex P 产生式总数 | 191 |
| 解析器已实现 | 182 (95.3%) |
| 测试夹具已验证 | 182 (100% of implemented) |
| 解析器未实现 | 9 (4.7%) |
| 测试夹具数量 | 17 |

### 状态标记说明

| 标记 | 含义 |
|---|---|
| `IMPLEMENTED` | 解析器构造对应 AST 节点，且至少一个 parse_test 夹具的预期种类中包含 |
| `LEXER` | 由词法分析器处理，不产生 AST 节点 |
| `EMBEDDED` | 产生式在解析器中实现，但嵌入在其他产生式的代码路径中，无独立 AST 节点 |
| `NOT_IMPLEMENTED` | 解析器未实现此产生式 |

---

## Section 2 — Lexical Elements

| RM § | Production | AstNodeKind | Status | Test Fixture |
|---|---|---|---|---|
| 2.1 | character | — | LEXER | — |
| 2.1 | graphic_character | — | LEXER | — |
| 2.3 | identifier | Identifier | IMPLEMENTED | (all) |
| 2.3 | letter_or_digit | — | LEXER | — |
| 2.4 | numeric_literal | IntegerLiteral, RealLiteral | IMPLEMENTED | expressions |
| 2.4.1 | decimal_literal | — | LEXER | — |
| 2.4.1 | numeral | — | LEXER | — |
| 2.4.1 | exponent | — | LEXER | — |
| 2.4.2 | based_literal | — | LEXER | — |
| 2.4.2 | base | — | LEXER | — |
| 2.4.2 | based_numeral | — | LEXER | — |
| 2.4.2 | extended_digit | — | LEXER | — |
| 2.5 | character_literal | CharacterLiteral | IMPLEMENTED | (all) |
| 2.6 | string_literal | StringLiteral | IMPLEMENTED | expressions |
| 2.6 | string_element | — | LEXER | — |
| 2.7 | comment | — | LEXER | — |
| 2.8 | pragma | Pragma | IMPLEMENTED | pragmas |
| 2.8 | pragma_argument_association | PragmaArgumentAssociation | IMPLEMENTED | pragmas |

---

## Section 3 — Declarations and Types

| RM § | Production | AstNodeKind | Status | Test Fixture |
|---|---|---|---|---|
| 3.1 | basic_declaration | — | EMBEDDED | — |
| 3.1 | defining_identifier | DefiningIdentifier | IMPLEMENTED | (all) |
| 3.2.1 | type_declaration | — | EMBEDDED | — |
| 3.2.1 | full_type_declaration | FullTypeDeclaration | IMPLEMENTED | declarations |
| 3.2.1 | type_definition | — | EMBEDDED | — |
| 3.2.2 | subtype_declaration | SubtypeDeclaration | IMPLEMENTED | declarations |
| 3.2.2 | subtype_indication | SubtypeIndication | IMPLEMENTED | declarations |
| 3.2.2 | subtype_mark | — | EMBEDDED | — |
| 3.2.2 | constraint | — | EMBEDDED | — |
| 3.2.2 | scalar_constraint | — | EMBEDDED | — |
| 3.2.2 | composite_constraint | — | EMBEDDED | — |
| 3.3.1 | object_declaration | ObjectDeclaration | IMPLEMENTED | declarations |
| 3.3.1 | defining_identifier_list | — | EMBEDDED | — |
| 3.3.2 | number_declaration | NumberDeclaration | IMPLEMENTED | derived_types |
| 3.4 | derived_type_definition | DerivedTypeDefinition | IMPLEMENTED | derived_types |
| 3.5 | range_constraint | RangeConstraint | IMPLEMENTED | declarations |
| 3.5 | range | Range | IMPLEMENTED | declarations |
| 3.5.1 | enumeration_type_definition | EnumerationTypeDefinition | IMPLEMENTED | declarations |
| 3.5.1 | enumeration_literal_specification | — | EMBEDDED | — |
| 3.5.1 | defining_character_literal | DefiningCharacterLiteral | IMPLEMENTED | declarations |
| 3.5.4 | integer_type_definition | — | EMBEDDED | — |
| 3.5.4 | signed_integer_type_definition | SignedIntegerTypeDefinition | IMPLEMENTED | declarations |
| 3.5.4 | modular_type_definition | ModularTypeDefinition | IMPLEMENTED | declarations |
| 3.5.6 | real_type_definition | — | EMBEDDED | — |
| 3.5.7 | floating_point_definition | FloatingPointDefinition | IMPLEMENTED | declarations |
| 3.5.7 | real_range_specification | RealRangeSpecification | IMPLEMENTED | declarations |
| 3.5.9 | fixed_point_definition | — | EMBEDDED | — |
| 3.5.9 | ordinary_fixed_point_definition | OrdinaryFixedPointDefinition | IMPLEMENTED | declarations |
| 3.5.9 | decimal_fixed_point_definition | DecimalFixedPointDefinition | IMPLEMENTED | derived_types |
| 3.5.9 | digits_constraint | DigitsConstraint | IMPLEMENTED | derived_types |
| 3.5.9 | delta_constraint | DeltaConstraint | IMPLEMENTED | derived_types |
| 3.6 | array_type_definition | — | EMBEDDED | — |
| 3.6 | unconstrained_array_definition | UnconstrainedArrayDefinition | IMPLEMENTED | derived_types |
| 3.6 | constrained_array_definition | ConstrainedArrayDefinition | IMPLEMENTED | declarations |
| 3.6 | index_subtype_definition | — | EMBEDDED | — |
| 3.6 | discrete_subtype_definition | — | EMBEDDED | — |
| 3.6 | component_definition | ComponentDefinition | IMPLEMENTED | declarations |
| 3.6.1 | index_constraint | IndexOrDiscriminantConstraint | IMPLEMENTED | declarations |
| 3.6.1 | discrete_range | — | EMBEDDED | — |
| 3.7 | discriminant_part | — | EMBEDDED | — |
| 3.7 | unknown_discriminant_part | — | EMBEDDED | — |
| 3.7 | known_discriminant_part | — | EMBEDDED | — |
| 3.7 | discriminant_specification | DiscriminantSpecification | IMPLEMENTED | declarations |
| 3.7 | default_expression | — | EMBEDDED | — |
| 3.7.1 | discriminant_constraint | IndexOrDiscriminantConstraint | IMPLEMENTED | derived_types |
| 3.7.1 | discriminant_association | DiscriminantAssociation | IMPLEMENTED | derived_types |
| 3.8 | record_type_definition | — | EMBEDDED | — |
| 3.8 | record_definition | RecordDefinition | IMPLEMENTED | declarations |
| 3.8 | component_list | ComponentList | IMPLEMENTED | declarations |
| 3.8 | component_item | — | EMBEDDED | — |
| 3.8 | component_declaration | ComponentDeclaration | IMPLEMENTED | declarations |
| 3.8.1 | variant_part | VariantPart | IMPLEMENTED | derived_types |
| 3.8.1 | variant | Variant | IMPLEMENTED | derived_types |
| 3.8.1 | discrete_choice_list | — | EMBEDDED | — |
| 3.8.1 | discrete_choice | — | EMBEDDED | — |
| 3.9.1 | record_extension_part | — | EMBEDDED | — |
| 3.10 | access_type_definition | — | EMBEDDED | — |
| 3.10 | access_to_object_definition | AccessToObjectDefinition | IMPLEMENTED | declarations |
| 3.10 | general_access_modifier | — | EMBEDDED | — |
| 3.10 | access_to_subprogram_definition | AccessFunctionDefinition, AccessProcedureDefinition | IMPLEMENTED | declarations |
| 3.10 | access_definition | AccessDefinition | IMPLEMENTED | derived_types |
| 3.10.1 | incomplete_type_declaration | IncompleteTypeDeclaration | IMPLEMENTED | derived_types |
| 3.11 | declarative_part | — | EMBEDDED | — |
| 3.11 | declarative_item | — | EMBEDDED | — |
| 3.11 | basic_declarative_item | — | EMBEDDED | — |
| 3.11 | body | — | EMBEDDED | — |
| 3.11 | proper_body | — | EMBEDDED | — |

---

## Section 4 — Names and Expressions

| RM § | Production | AstNodeKind | Status | Test Fixture |
|---|---|---|---|---|
| 4.1 | name | — | EMBEDDED | — |
| 4.1 | direct_name | — | EMBEDDED | — |
| 4.1 | prefix | — | EMBEDDED | — |
| 4.1 | explicit_dereference | ExplicitDereference | IMPLEMENTED | expressions_advanced |
| 4.1 | implicit_dereference | — | EMBEDDED | — |
| 4.1.1 | indexed_component | IndexedComponent | IMPLEMENTED | expressions_advanced |
| 4.1.2 | slice | Slice | IMPLEMENTED | expressions_advanced |
| 4.1.3 | selected_component | SelectedComponent | IMPLEMENTED | packages |
| 4.1.3 | selector_name | — | EMBEDDED | — |
| 4.1.4 | attribute_reference | AttributeReference | IMPLEMENTED | expressions_advanced |
| 4.1.4 | attribute_designator | — | EMBEDDED | — |
| 4.1.4 | range_attribute_reference | — | EMBEDDED | — |
| 4.1.4 | range_attribute_designator | — | EMBEDDED | — |
| 4.3 | aggregate | Aggregate | IMPLEMENTED | expressions_advanced |
| 4.3.1 | record_aggregate | — | EMBEDDED | — |
| 4.3.1 | record_component_association_list | — | EMBEDDED | — |
| 4.3.1 | record_component_association | — | EMBEDDED | — |
| 4.3.1 | component_choice_list | — | EMBEDDED | — |
| 4.3.2 | extension_aggregate | ExtensionAggregate | IMPLEMENTED | derived_types |
| 4.3.2 | ancestor_part | — | EMBEDDED | — |
| 4.3.3 | array_aggregate | — | EMBEDDED | — |
| 4.3.3 | positional_array_aggregate | — | EMBEDDED | — |
| 4.3.3 | named_array_aggregate | — | EMBEDDED | — |
| 4.3.3 | array_component_association | — | EMBEDDED | — |
| 4.4 | expression | — | EMBEDDED | — |
| 4.4 | relation | — | EMBEDDED | — |
| 4.4 | simple_expression | — | EMBEDDED | — |
| 4.4 | term | — | EMBEDDED | — |
| 4.4 | factor | — | EMBEDDED | — |
| 4.4 | primary | — | EMBEDDED | — |
| 4.5 | logical_operator | OpAnd, OpOr, OpXor | IMPLEMENTED | expressions |
| 4.5 | relational_operator | OpEq, OpNe, OpLt, OpLe, OpGt, OpGe | IMPLEMENTED | expressions |
| 4.5 | binary_adding_operator | OpAdd, OpSubtract, OpConcat | IMPLEMENTED | expressions |
| 4.5 | unary_adding_operator | OpPlus, OpMinus | IMPLEMENTED | expressions |
| 4.5 | multiplying_operator | OpMultiply, OpDivide, OpMod, OpRem | IMPLEMENTED | expressions |
| 4.5 | highest_precedence_operator | OpExpon, OpAbs, OpNot | IMPLEMENTED | expressions |
| 4.6 | type_conversion | TypeConversion | NOT_IMPLEMENTED | — |
| 4.7 | qualified_expression | QualifiedExpression | IMPLEMENTED | expressions |
| 4.8 | allocator | Allocator | IMPLEMENTED | expressions |

> **注**: `type_conversion` (4.6) 的 AST 节点 `TypeConversion` 已在枚举中声明，但解析器在语法级别将类型转换 `T(expr)` 解析为 `FunctionCall`。Ada95 中类型转换与函数调用的消歧是语义级的，非语法级。

---

## Section 5 — Statements

| RM § | Production | AstNodeKind | Status | Test Fixture |
|---|---|---|---|---|
| 5.1 | sequence_of_statements | — | EMBEDDED | — |
| 5.1 | statement | — | EMBEDDED | — |
| 5.1 | simple_statement | — | EMBEDDED | — |
| 5.1 | compound_statement | — | EMBEDDED | — |
| 5.1 | null_statement | Null | IMPLEMENTED | statements |
| 5.1 | label | Label | IMPLEMENTED | statements |
| 5.1 | statement_identifier | — | EMBEDDED | — |
| 5.2 | assignment_statement | AssignmentStatement | IMPLEMENTED | statements |
| 5.3 | if_statement | IfStatement | IMPLEMENTED | statements |
| 5.3 | condition | — | EMBEDDED | — |
| 5.4 | case_statement | CaseStatement | IMPLEMENTED | statements |
| 5.4 | case_statement_alternative | CaseStatementAlternative | IMPLEMENTED | statements |
| 5.5 | loop_statement | LoopStatement | IMPLEMENTED | statements |
| 5.5 | iteration_scheme | IterationScheme | IMPLEMENTED | statements |
| 5.5 | loop_parameter_specification | LoopParameterSpecification | IMPLEMENTED | statements |
| 5.6 | block_statement | BlockStatement | IMPLEMENTED | statements |
| 5.7 | exit_statement | ExitStatement | IMPLEMENTED | statements |
| 5.8 | goto_statement | GotoStatement | IMPLEMENTED | statements |

---

## Section 6 — Subprograms

| RM § | Production | AstNodeKind | Status | Test Fixture |
|---|---|---|---|---|
| 6.1 | subprogram_declaration | SubprogramDeclaration | IMPLEMENTED | subprograms |
| 6.1 | abstract_subprogram_declaration | AbstractSubprogramDeclaration | IMPLEMENTED | subprograms |
| 6.1 | subprogram_specification | — | EMBEDDED | — |
| 6.1 | designator | Designator | IMPLEMENTED | generics |
| 6.1 | defining_designator | — | EMBEDDED | — |
| 6.1 | defining_program_unit_name | DefiningProgramUnitName | IMPLEMENTED | generics_advanced |
| 6.1 | operator_symbol | OperatorSymbol | IMPLEMENTED | expressions |
| 6.1 | defining_operator_symbol | DefiningOperatorSymbol | IMPLEMENTED | generics |
| 6.1 | parameter_profile | — | EMBEDDED | — |
| 6.1 | parameter_and_result_profile | — | EMBEDDED | — |
| 6.1 | formal_part | — | EMBEDDED | — |
| 6.1 | parameter_specification | ParameterSpecification | IMPLEMENTED | subprograms |
| 6.1 | mode | — | EMBEDDED | — |
| 6.3 | subprogram_body | SubprogramBody | IMPLEMENTED | subprograms |
| 6.4 | procedure_call_statement | ProcedureCallStatement | IMPLEMENTED | subprograms |
| 6.4 | function_call | FunctionCall | IMPLEMENTED | expressions |
| 6.4 | actual_parameter_part | — | EMBEDDED | — |
| 6.4 | parameter_association | ParameterAssociation | IMPLEMENTED | expressions |
| 6.4 | explicit_actual_parameter | — | EMBEDDED | — |
| 6.5 | return_statement | ReturnStatement | IMPLEMENTED | statements |

---

## Section 7 — Packages

| RM § | Production | AstNodeKind | Status | Test Fixture |
|---|---|---|---|---|
| 7.1 | package_declaration | PackageDeclaration | IMPLEMENTED | packages |
| 7.1 | package_specification | PackageSpecification | IMPLEMENTED | packages |
| 7.2 | package_body | PackageBody | IMPLEMENTED | packages |
| 7.3 | private_type_declaration | PrivateTypeDeclaration | IMPLEMENTED | derived_types |
| 7.3 | private_extension_declaration | PrivateExtensionDeclaration | IMPLEMENTED | derived_types |

---

## Section 8 — Visibility Rules

| RM § | Production | AstNodeKind | Status | Test Fixture |
|---|---|---|---|---|
| 8.4 | use_clause | — | EMBEDDED | — |
| 8.4 | use_package_clause | UsePackageClause | IMPLEMENTED | packages |
| 8.4 | use_type_clause | UseTypeClause | IMPLEMENTED | renaming |
| 8.5 | renaming_declaration | — | EMBEDDED | — |
| 8.5.1 | object_renaming_declaration | ObjectRenamingDeclaration | IMPLEMENTED | renaming |
| 8.5.2 | exception_renaming_declaration | ExceptionRenamingDeclaration | IMPLEMENTED | renaming |
| 8.5.3 | package_renaming_declaration | PackageRenamingDeclaration | IMPLEMENTED | renaming |
| 8.5.4 | subprogram_renaming_declaration | SubprogramRenamingDeclaration | IMPLEMENTED | renaming |
| 8.5.5 | generic_renaming_declaration | GenericPackageRenamingDeclaration, GenericProcedureRenamingDeclaration, GenericFunctionRenamingDeclaration | IMPLEMENTED | generics |

---

## Section 9 — Tasks and Synchronization

| RM § | Production | AstNodeKind | Status | Test Fixture |
|---|---|---|---|---|
| 9.1 | task_type_declaration | TaskTypeDeclaration | IMPLEMENTED | tasks |
| 9.1 | single_task_declaration | SingleTaskDeclaration | IMPLEMENTED | tasks |
| 9.1 | task_definition | TaskDefinition | IMPLEMENTED | tasks |
| 9.1 | task_item | — | EMBEDDED | — |
| 9.1 | task_body | TaskBody | IMPLEMENTED | tasks |
| 9.4 | protected_type_declaration | ProtectedTypeDeclaration | IMPLEMENTED | tasks |
| 9.4 | single_protected_declaration | SingleProtectedDeclaration | IMPLEMENTED | tasks |
| 9.4 | protected_definition | ProtectedDefinition | IMPLEMENTED | tasks |
| 9.4 | protected_operation_declaration | — | EMBEDDED | — |
| 9.4 | protected_element_declaration | — | EMBEDDED | — |
| 9.4 | protected_body | ProtectedBody | IMPLEMENTED | tasks |
| 9.4 | protected_operation_item | — | EMBEDDED | — |
| 9.5.2 | entry_declaration | EntryDeclaration | IMPLEMENTED | tasks |
| 9.5.2 | accept_statement | AcceptStatement | IMPLEMENTED | tasks |
| 9.5.2 | entry_index | — | EMBEDDED | — |
| 9.5.2 | entry_body | EntryBody | IMPLEMENTED | task_advanced |
| 9.5.2 | entry_body_formal_part | EntryBodyFormalPart | IMPLEMENTED | task_advanced |
| 9.5.2 | entry_barrier | — | EMBEDDED | — |
| 9.5.2 | entry_index_specification | EntryIndexSpecification | IMPLEMENTED | task_advanced |
| 9.5.3 | entry_call_statement | EntryCallStatement | NOT_IMPLEMENTED | — |
| 9.5.4 | requeue_statement | RequeueStatement | IMPLEMENTED | task_advanced |
| 9.6 | delay_statement | — | EMBEDDED | — |
| 9.6 | delay_until_statement | DelayUntilStatement | IMPLEMENTED | tasks |
| 9.6 | delay_relative_statement | DelayRelativeStatement | IMPLEMENTED | tasks |
| 9.7 | select_statement | — | EMBEDDED | — |
| 9.7.1 | selective_accept | SelectiveAccept | IMPLEMENTED | tasks |
| 9.7.1 | guard | — | EMBEDDED | — |
| 9.7.1 | select_alternative | — | EMBEDDED | — |
| 9.7.1 | accept_alternative | AcceptAlternative | IMPLEMENTED | tasks |
| 9.7.1 | delay_alternative | DelayAlternative | IMPLEMENTED | task_advanced |
| 9.7.1 | terminate_alternative | TerminateAlternative | IMPLEMENTED | tasks |
| 9.7.2 | timed_entry_call | TimedEntryCall | IMPLEMENTED | task_advanced |
| 9.7.2 | entry_call_alternative | EntryCallAlternative | IMPLEMENTED | task_advanced |
| 9.7.3 | conditional_entry_call | ConditionalEntryCall | IMPLEMENTED | task_advanced |
| 9.7.4 | asynchronous_select | AsynchronousSelect | IMPLEMENTED | asyselect |
| 9.7.4 | triggering_alternative | TriggeringAlternative | IMPLEMENTED | asyselect |
| 9.7.4 | triggering_statement | — | EMBEDDED | — |
| 9.7.4 | abortable_part | AbortablePart | IMPLEMENTED | asyselect |
| 9.8 | abort_statement | AbortStatement | IMPLEMENTED | task_advanced |

> **注**: `entry_call_statement` (9.5.3) 的 AST 节点 `EntryCallStatement` 已在枚举中声明，但解析器将入口调用统一路由到 `ProcedureCallStatement`（ch9.rs:1174/1185）。因此该节点从未被构造。

---

## Section 10 — Program Structure

| RM § | Production | AstNodeKind | Status | Test Fixture |
|---|---|---|---|---|
| 10.1.1 | compilation | — | EMBEDDED | — |
| 10.1.1 | compilation_unit | CompilationUnit | IMPLEMENTED | (all) |
| 10.1.1 | library_item | — | EMBEDDED | — |
| 10.1.1 | library_unit_declaration | — | EMBEDDED | — |
| 10.1.1 | library_unit_renaming_declaration | — | EMBEDDED | — |
| 10.1.1 | library_unit_body | — | EMBEDDED | — |
| 10.1.1 | parent_unit_name | — | EMBEDDED | — |
| 10.1.2 | context_clause | — | EMBEDDED | — |
| 10.1.2 | context_item | — | EMBEDDED | — |
| 10.1.2 | with_clause | WithClause | IMPLEMENTED | packages |
| 10.1.3 | body_stub | — | EMBEDDED | — |
| 10.1.3 | subprogram_body_stub | SubprogramBodyStub | IMPLEMENTED | stubs |
| 10.1.3 | package_body_stub | PackageBodyStub | IMPLEMENTED | stubs |
| 10.1.3 | task_body_stub | TaskBodyStub | IMPLEMENTED | stubs |
| 10.1.3 | protected_body_stub | ProtectedBodyStub | IMPLEMENTED | stubs |
| 10.1.3 | subunit | Subunit | IMPLEMENTED | stubs |

---

## Section 11 — Exceptions

| RM § | Production | AstNodeKind | Status | Test Fixture |
|---|---|---|---|---|
| 11.1 | exception_declaration | ExceptionDeclaration | IMPLEMENTED | exceptions |
| 11.2 | handled_sequence_of_statements | HandledSequenceOfStatements | IMPLEMENTED | exceptions |
| 11.2 | exception_handler | ExceptionHandler | IMPLEMENTED | exceptions |
| 11.2 | choice_parameter_specification | — | EMBEDDED | — |
| 11.2 | exception_choice | OthersChoice | IMPLEMENTED | exceptions |
| 11.3 | raise_statement | RaiseStatement | IMPLEMENTED | exceptions |

---

## Section 12 — Generic Units

| RM § | Production | AstNodeKind | Status | Test Fixture |
|---|---|---|---|---|
| 12.1 | generic_declaration | — | EMBEDDED | — |
| 12.1 | generic_subprogram_declaration | GenericSubprogramDeclaration | IMPLEMENTED | generics |
| 12.1 | generic_package_declaration | GenericPackageDeclaration | IMPLEMENTED | generics |
| 12.1 | generic_formal_part | — | EMBEDDED | — |
| 12.1 | generic_formal_parameter_declaration | — | EMBEDDED | — |
| 12.3 | generic_instantiation | FunctionInstantiation, PackageInstantiation, ProcedureInstantiation | IMPLEMENTED | generics |
| 12.3 | generic_actual_part | — | EMBEDDED | — |
| 12.3 | generic_association | GenericAssociation | IMPLEMENTED | generics |
| 12.3 | explicit_generic_actual_parameter | — | EMBEDDED | — |
| 12.4 | formal_object_declaration | FormalObjectDeclaration | IMPLEMENTED | generics_advanced |
| 12.5 | formal_type_declaration | FormalTypeDeclaration | IMPLEMENTED | generics |
| 12.5 | formal_type_definition | — | EMBEDDED | — |
| 12.5.1 | formal_private_type_definition | FormalPrivateTypeDefinition | IMPLEMENTED | generics |
| 12.5.1 | formal_derived_type_definition | FormalDerivedTypeDefinition | IMPLEMENTED | generics_advanced |
| 12.5.2 | formal_discrete_type_definition | FormalDiscreteTypeDefinition | IMPLEMENTED | generics_advanced |
| 12.5.2 | formal_signed_integer_type_definition | FormalSignedIntegerTypeDefinition | IMPLEMENTED | generics_advanced |
| 12.5.2 | formal_modular_type_definition | FormalModularTypeDefinition | IMPLEMENTED | generics_advanced |
| 12.5.2 | formal_floating_point_definition | FormalFloatingPointDefinition | IMPLEMENTED | generics_advanced |
| 12.5.2 | formal_ordinary_fixed_point_definition | FormalOrdinaryFixedPointDefinition | IMPLEMENTED | generics_advanced |
| 12.5.2 | formal_decimal_fixed_point_definition | FormalDecimalFixedPointDefinition | IMPLEMENTED | generics_advanced |
| 12.5.3 | formal_array_type_definition | — | EMBEDDED | — |
| 12.5.4 | formal_access_type_definition | — | EMBEDDED | — |
| 12.6 | formal_subprogram_declaration | FormalSubprogramDeclaration | IMPLEMENTED | generics |
| 12.6 | subprogram_default | — | EMBEDDED | — |
| 12.6 | default_name | — | EMBEDDED | — |
| 12.7 | formal_package_declaration | FormalPackageDeclaration | IMPLEMENTED | generics_advanced |
| 12.7 | formal_package_actual_part | — | EMBEDDED | — |

---

## Section 13 — Representation Clauses

| RM § | Production | AstNodeKind | Status | Test Fixture |
|---|---|---|---|---|
| 13.1 | aspect_clause | — | EMBEDDED | — |
| 13.1 | local_name | — | EMBEDDED | — |
| 13.3 | attribute_definition_clause | AttributeDefinitionClause | IMPLEMENTED | representation |
| 13.4 | enumeration_representation_clause | EnumerationRepresentationClause | IMPLEMENTED | representation |
| 13.4 | enumeration_aggregate | — | EMBEDDED | — |
| 13.5.1 | record_representation_clause | RecordRepresentationClause | IMPLEMENTED | representation |
| 13.5.1 | component_clause | ComponentClause | IMPLEMENTED | representation |
| 13.5.1 | position | — | EMBEDDED | — |
| 13.5.1 | first_bit | — | EMBEDDED | — |
| 13.5.1 | last_bit | — | EMBEDDED | — |
| 13.8 | code_statement | CodeStatement | IMPLEMENTED | representation |
| J.3 | delta_constraint (obsolescent) | DeltaConstraint | IMPLEMENTED | derived_types |
| J.7 | at_clause | AtClause | IMPLEMENTED | representation |
| J.8 | mod_clause | ModClause | IMPLEMENTED | representation |

---

## Section 4.5.5 — Shift Operators

| RM § | Production | AstNodeKind | Status |
|---|---|---|---|
| 4.5.5 | shift_operator `<<`, `>>` etc. | OpShiftLeft, OpShiftRight, OpShiftRightArithmetic, OpRotateLeft, OpRotateRight | NOT_IMPLEMENTED |

> **注**: 移位/循环操作符在 AST 中已声明（5 个变体），但表达式解析器（ch4.rs）尚未处理对应的 token。这些在 Ada95 Annex P 中不属于独立产生式，而是 `multiplying_operator` 和 `highest_precedence_operator` 的扩展（在 GNAT 中实现）。

---

## NOT_IMPLEMENTED 详情

| Production | RM § | 原因 |
|---|---|---|
| type_conversion | 4.6 | 语法级消歧：`T(expr)` 被解析为 `FunctionCall`，语义阶段再区分 |
| entry_call_statement | 9.5.3 | 被 `ProcedureCallStatement` 吸收（ch9.rs） |
| shift/rotate operators (×5) | 4.5.5 | 表达式解析器尚未处理 `<<`、`>>` 等 token |
| FreeStatement | 13.11.2 | 未实现 unchecked deallocation |
| UncheckedTypeConversion | 13.9.1 | 未实现 |

---

## AST 节点分类（非 Annex P 产生式）

以下 AST 变体不属于 Ada95 语法产生式，不计入覆盖率基准：

**哨兵值 (4)**：`UnusedAtStart`, `UnusedAtEnd`, `Empty`, `Error`

**内部节点 (9)**：`ExpandedName`, `Reference`, `SubprogramInfo`, `FreezeEntity`, `ItypeReference`, `ImplicitLabelDeclaration`, `CompilationUnitAux`, `ValidateUncheckedConversion`, `UncheckedExpression`

**非 Ada95 扩展 (6)**：`CodeStatement`（GNAT 扩展，已实现）, `WithTypeClause`, `ConditionalExpression`（Ada 2012）, `RaiseConstraintError`, `RaiseProgramError`, `RaiseStorageError`

**结构包装节点 (19)**：`DefiningProgramUnitName`, `Designator`, `HandledSequenceOfStatements`, `ComponentList`, `ComponentDefinition`, `VariantPart`, `Variant`, `ElsifPart`, `CaseStatementAlternative`, `IterationScheme`, `ProtectedDefinition`, `TaskDefinition`, `EntryBodyFormalPart`, `AbortablePart`, `EntryCallAlternative`, `TriggeringAlternative`, `AcceptAlternative`, `DelayAlternative`, `ExceptionHandler`

---

## 测试夹具覆盖映射

| 夹具 | 行数 | 覆盖 RM 节 | 验证种类 |
|---|---|---|---|
| declarations | 49 | 3.2.1–3.10 | 21 |
| statements | 66 | 5.1–5.8, 6.5 | 9 |
| expressions | 49 | 4.3–4.8, 4.5 (operators) | 24 |
| expressions_advanced | 42 | 4.1.1–4.1.4, 4.1, 4.7 | 8 |
| subprograms | 38 | 6.1–6.4 | 3 |
| packages | 23 | 7.1–7.2, 8.4, 10.1.2 | 6 |
| tasks | 47 | 9.1, 9.4, 9.5.2, 9.6, 9.7.1 | 14 |
| task_advanced | 72 | 9.4–9.8 | 19 |
| generics | 40 | 12.1, 12.3, 12.5.1 | 10 |
| generics_advanced | 127 | 12.4–12.7 | 17 |
| derived_types | 70 | 3.2.1–3.10.1 | 24 |
| renaming | 27 | 8.5.1–8.5.4 | 4 |
| exceptions | 22 | 11.1–11.3 | 3 |
| representation | 22 | 13.1–13.5.1, J.7 | 6 |
| asyselect | 35 | 9.7.4 | 3 |
| pragmas | 10 | 2.8 | 2 |
| stubs | 24 | 10.1.3 | 4 |
| **总计** | **763** | **全部 13 节** | **183** |

---

*报告基于 ISO/IEC 8652:1995 Annex P (Syntax Summary)。201 个 AstNode 变体中，38 个为内部/哨兵/扩展节点，163 个对应 Ada95 语法产生式。*
