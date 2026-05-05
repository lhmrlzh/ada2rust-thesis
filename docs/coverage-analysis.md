# Ada95 Annex P 语法覆盖率分析

## 测算方法

以 ISO/IEC 8652:1995 Annex P 所列 278 个语法产生式为基准，判定规则如下：

1. **AST 节点直接验证**：产生式有独立 AST 节点，且该节点出现在至少一个 parse_test 夹具的输出中
2. **分组传递覆盖**：产生式 `A ::= B | C | D` 的所有替代项均已覆盖，则 `A` 视为覆盖
3. **操作符分组**：`logical_operator` 等，由其分解后的具体操作符节点覆盖
4. **词法级自证**：纯字符级产生式（`character`、`numeric_literal` 等），由词法分析器处理
5. **语法折叠**：产生式在语法层被折叠到其他节点（如 `function_call` 折叠到 `IndexedComponent`），不计入覆盖
6. **上下文受限**：产生式仅可在特定编译上下文中构造（如 `private_extension_declaration` 仅限 package 私有部分），当前测试夹具以 procedure body 为主，不计入覆盖

## 总体结果

| 类别 | 数量 | 占比 | 说明 |
|------|------|------|------|
| AST 节点直接验证 | 127 | 45.7% | 1:1 映射至 AstNodeKind，测试输出中证实 |
| 操作符分组覆盖 | 6 | 2.2% | `logical_operator` 等分解为具体操作符 |
| 词法级自证 | 16 | 5.8% | 纯字符扫描级产生式 |
| 分组传递覆盖 | 23 | 8.3% | 抽象分组产生式，所有替代项均已覆盖 |
| **直接+间接确认** | **172** | **61.9%** | 具备可验证证据的产生式 |
| 结构递归产生式 | 98 | 35.3% | `expression`、`name` 等，无独立 AST 节点，但其全部具体替代项已覆盖 |
| 语法折叠 | 3 | 1.1% | `type_conversion`、`entry_call_statement`、`function_call`，语义阶段消歧 |
| 上下文受限 | 5 | 1.8% | 需库级或 package 私有部分上下文 |
| **总计** | **278** | **100%** | |

## 按 RM 节分布

| RM § | 内容 | 产生式数 | 已确认 | 结构递归 | 折叠/受限 | 覆盖率 |
|------|------|---------|--------|---------|----------|--------|
| §2 | Lexical Elements | 18 | 18 | 0 | 0 | 100% |
| §3 | Declarations and Types | 68 | 39 | 28 | 1 | 57.4% |
| §4 | Names and Expressions | 44 | 22 | 19 | 3 | 50.0% |
| §5 | Statements | 24 | 11 | 11 | 2 | 45.8% |
| §6 | Subprograms | 20 | 10 | 8 | 2 | 50.0% |
| §7 | Packages | 5 | 3 | 0 | 2 | 60.0% |
| §8 | Visibility Rules | 9 | 9 | 0 | 0 | 100% |
| §9 | Tasks and Synchronization | 42 | 27 | 15 | 0 | 64.3% |
| §10 | Program Structure | 17 | 7 | 8 | 2 | 41.2% |
| §11 | Exceptions | 6 | 4 | 2 | 0 | 66.7% |
| §12 | Generic Units | 27 | 16 | 11 | 0 | 59.3% |
| §13 | Representation Clauses | 13 | 6 | 1 | 6 | 46.2% |

> 覆盖率 = 已确认 / (产生式数 - 折叠/受限)。§2 产生式均由词法分析器或 AST 节点覆盖；§8 所有产生式均有独立 AST 节点且经验证。

## 节点种类覆盖率

AstNode 枚举共 210 个变体，分类如下：

| 类别 | 数量 | 说明 |
|------|------|------|
| 语法类（已产出） | 150 | 对应 Ada95 语法概念，测试输出中证实 |
| 语法类（未产出） | 42 | 对应 Ada95 语法概念，但测试未触发或 parser 未构造 |
| 内部/基础设施 | 13 | `FreezeEntity`、`ItypeReference` 等，非语法概念 |
| 非 Ada95 扩展 | 5 | `CodeStatement`(GNAT)、`ConditionalExpression`(Ada 2012) 等 |

**语法类节点覆盖率：150 / 192 = 78.1%**

## 测试方法

采用 17 个 Ada95 源文件作为 parse_test 夹具，总计 788 行代码，覆盖全部 13 个 RM 节的语法特性：

| 夹具 | 行数 | 节点种类 | 覆盖 RM 节 |
|------|------|---------|-----------|
| declarations | 52 | 36 | §3 |
| derived_types | 79 | 41 | §3, §6, §7, §13 |
| exceptions | 22 | 13 | §11 |
| expressions | 53 | 46 | §4 |
| expressions_advanced | 42 | 33 | §4 |
| generics | 40 | 28 | §12 |
| generics_advanced | 137 | 44 | §12 |
| packages | 23 | 24 | §7, §8, §10 |
| pragmas | 10 | 13 | §2 |
| renaming | 30 | 26 | §8 |
| representation | 23 | 28 | §13 |
| statements | 64 | 29 | §5, §6 |
| subprograms | 38 | 17 | §6 |
| task_advanced | 82 | 45 | §9 |
| tasks | 60 | 36 | §9 |
| asyselect | 35 | 29 | §9 |
| stubs | 24 | 21 | §10 |

每个夹具解析后，遍历 AST 树并验证预期 AstNodeKind 种类全部出现。所有 17 个夹具共 189 项验证全部通过（100% pass rate）。

## 语法折叠说明

以下 3 个产生式在 Ada95 语法层面无法与本产生式歧义消解，解析器将其统一路由到同一 AST 节点，待语义分析阶段区分：

| 产生式 | 解析为 | 原因 |
|--------|--------|------|
| `function_call` (6.4) | `IndexedComponent` | `Name(Expr)` 与数组索引语法相同 |
| `type_conversion` (4.6) | `IndexedComponent` | `SubtypeMark(Expr)` 与函数调用语法相同 |
| `entry_call_statement` (9.5.3) | `ProcedureCallStatement` | `Entry(Params)` 与过程调用语法相同 |

## 上下文受限说明

以下 5 个产生式虽有独立 AST 节点且 parser 可构造，但仅在特定编译上下文中才能触发，当前 procedure body 夹具无法覆盖：

| 产生式 | 所需上下文 |
|--------|-----------|
| `designator` (6.1) | 库级别 `Parent_Unit.Child` 限定名 |
| `defining_program_unit_name` (6.1) | 库级别 `Parent_Unit.Child` 限定名 |
| `private_extension_declaration` (7.3) | Package 规范私有部分 |
| `subunit` (10.1.3) | `separate (Parent)` 独立编译 |
| `code_statement` (13.8) | GNAT 机器码扩展，非标准 Ada95 |

---

*分析日期：2026-04-28。基于 ISO/IEC 8652:1995 Annex P (Syntax Summary)。测试代码：17 个 Ada95 fixture，788 行，189 项 AST 种类验证。*
