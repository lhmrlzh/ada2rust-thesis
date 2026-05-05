# 测试方案与使用流程

## 测试体系概览

| 测试层 | 测试目标 | 入口 | 类型 |
|--------|----------|------|------|
| Lexer 词法分析 | Token 识别正确性 | `cargo test --test tokenize_test` | 夹具驱动 |
| Lexer 单元测试 | 字面量解析 (nlit/slit) | `cargo test -p lexer` | 单元测试 |
| Parser 语法解析 | AST 结构正确性 | `cargo test --test parse_test` | 夹具驱动 + AST 验证 |
| Parser 性能测试 | Arena 回收策略对比 | `cargo test --test performance_test` | 性能基准 |
| Parser 重复合并测试 | 大规模输入下的 Arena 行为 | `cargo test --test performance_test -- --exact performance_test_repeated` | 性能基准 |
| CLI 二进制 | 端到端转译 | `cargo run --bin ada2rust <file>` | 手动验证 |

---

## 1. Lexer 测试

### 1.1 夹具测试

测试文件位于 `crates/lexer/tests/fixtures/*.adb`，覆盖 Ada95 词法的全部特性。

```bash
cargo test --test tokenize_test                     # 全部 lexer 夹具
cargo test --test tokenize_test -- --nocapture      # 详细输出
```

输出文件位于 `crates/lexer/tests/output/`，每个 `.adb` 对应一个 `.out` 文件。

### 1.2 单元测试

位于 `crates/lexer/src/lib.rs`，测试数值字面量 (`nlit`) 和字符串字面量 (`slit`)：

```bash
cargo test -p lexer                                 # lexer crate 全部单元测试
```

### 1.3 夹具覆盖范围

| 类别 | 测试文件 | 覆盖项 |
|------|----------|--------|
| 字面量 | `literals_comprehensive.adb` | 整数、浮点、字符、字符串字面量，含进制前缀 |
| 运算符 | `operators_comprehensive.adb` | 算术、关系、逻辑、短路、字符串连接 |
| 分隔符 | `delimiters_comprehensive.adb` | 括号、点号、范围、箭头、分号等 |
| 关键字 | `keywords_comprehensive.adb` | 声明、控制流、异常处理、标签 |
| 标识符 | `identifiers_comprehensive.adb` | 简单、下划线、大小写、数字混合 |
| 注释 | `comments_comprehensive.adb` | 单行、行尾、UTF-8 |
| 属性 | `attributes_comprehensive.adb` | 类型属性、数组属性、转换属性 |
| 编译指示 | `pragmas_comprehensive.adb` | pragma 语法 |
| 边界情况 | `edge_cases.adb` | 数字与标识符相邻、多空格、长数字 |
| UTF-8 | `utf8_support.adb` | 中、日、韩、希腊文字符串 |
| 包声明 | `package_declaration.adb` | package/package body 结构 |
| 记录类型 | `record_types.adb` | record 定义中的词法元素 |

---

## 2. Parser 测试

### 2.1 语法解析正确性

测试文件位于 `crates/parser/tests/fixtures/parse/*.adb`，共 17 个。

```bash
cargo test --test parse_test                    # 全部 parser 夹具
```

每个夹具的测试过程：
1. 解析 `.adb` 文件生成 AST
2. 校验根节点为 `CompilationUnit` 且无 ERROR 标记
3. 遍历 AST 树验证所有 `NodeId` 引用有效
4. 统计 `AstNodeKind` 出现次数
5. 对比 `expected_kinds_for()` 中声明的预期类型是否全部出现

输出文件位于 `crates/parser/tests/output/parse/<fixture>.txt`，包含验证结果、AST 节点统计和完整 AST dump。

### 2.2 Parser 夹具清单

| 夹具 | 覆盖语法 |
|------|----------|
| `declarations.adb` | 对象声明、类型定义 (enum/integer/modular/float/array/record)、子类型 |
| `derived_types.adb` | 派生类型、不完全类型、私有类型、变体记录 |
| `exceptions.adb` | 异常声明、raise 语句 |
| `expressions.adb` | 算术/关系/逻辑运算符、allocator |
| `expressions_advanced.adb` | 聚合、切片、索引组件、限定表达式 |
| `generics.adb` | 泛型包/子程序声明与实例化 |
| `generics_advanced.adb` | 形式类型定义、形式对象/子程序/包 |
| `packages.adb` | 包声明、包体、with/use 子句 |
| `pragmas.adb` | pragma 声明 |
| `renaming.adb` | 对象/异常/子程序/包重命名 |
| `representation.adb` | 枚举表示、记录表示、at 子句 |
| `statements.adb` | if/loop/case/block/goto/赋值/过程调用 |
| `stubs.adb` | 子程序体/包体/task/protected 体桩 |
| `subprograms.adb` | 过程/函数声明、参数模式、嵌套子程序 |
| `tasks.adb` | task 类型/体、entry、accept |
| `task_advanced.adb` | protected、selective accept、条件调用、定时调用 |
| `asyselect.adb` | 异步 select |

### 2.3 添加新夹具

1. 在 `crates/parser/tests/fixtures/parse/` 创建 `<name>.adb`
2. 在 `parse_test.rs` 的 `expected_kinds_for()` 中添加对应的 `AstNodeKind` 列表
3. 运行 `cargo test --test parse_test` 验证

夹具必须是完整的 Ada95 编译单元（以 `procedure <Name> is` 开头）。

---

## 3. 性能测试

### 3.1 测试原理

对比两种 Arena 内存管理策略在解析大规模输入时的表现：

- **recycle-nodes**: 节点删除后放入 `free_list`，下次分配时复用 index（默认策略）
- **no-recycle**: 节点只追加不回收，已删除节点成为死槽位（空洞）

### 3.2 测试方法

#### 单文件测试

每个夹具独立解析 `PERF_REPEAT` 次（默认 5 次），每次在新 `Parser` 实例中运行：

```bash
PERF_REPEAT=10 cargo test -p parser --test performance_test -- --exact performance_test
```

输出: `crates/parser/tests/output/perf/single/{debug,release}/{recycle-nodes,no-recycle}/`

#### 重复合并测试 (Repeated/Combined)

将同一份夹具代码重复 N 次（每次重命名子程序名），包裹在一个外层过程中一次解析，模拟中大型项目的累积效应：

```bash
# Debug: 100 次合并
PERF_COMBINE=100 cargo test -p parser --test performance_test -- --exact performance_test_repeated

# Release: 500 次合并
PERF_COMBINE=500 cargo test -p parser --test performance_test --release -- --exact performance_test_repeated

# 关闭回收
PERF_COMBINE=100 cargo test -p parser --test performance_test --no-default-features -- --exact performance_test_repeated
```

生成的合并源码保留为 `output/perf/combined/{debug,release}/{mode}/*.combined.adb`。

### 3.3 一键脚本

```bash
# Debug 100x（仅 debug，默认）
./crates/parser/tests/scripts/perf.sh

# Debug 100x + Release 500x
RELEASE=1 ./crates/parser/tests/scripts/perf.sh

# 仅 Release
RELEASE_ONLY=1 ./crates/parser/tests/scripts/perf.sh

# 自定义合并次数
PERF_COMBINE_DEBUG=200 PERF_COMBINE_RELEASE=1000 RELEASE=1 \
  ./crates/parser/tests/scripts/perf.sh
```

脚本自动完成：
1. 运行所有测试组合（debug/release × recycle/no-recycle）
2. 解析各 `summary.txt` 提取耗时、RSS、arena 指标
3. 计算 Slot 节约率、RSS 节约率
4. 生成 `crates/parser/tests/output/perf/reports/performance-report-{date}.md`

### 3.4 性能测试夹具

| 夹具 | 行数 | 特征 |
|------|------|------|
| `aggregate_heavy` | 364 | 密集聚合类型定义，几乎无 `scope_abort` |
| `complex_churn` | 284 | 重度错误恢复，大量 `scope_abort` |
| `comprehensive_demo` | 886 | 声明/语句/表达式均衡混合 |
| `error_frequent` | 340 | 多处语法错误触发 resync + abort |
| `large_valid` | 590 | 大量合法代码，线性解析 |

### 3.5 关键指标

| 指标 | 含义 |
|------|------|
| `elapsed_ms` | 解析耗时（不含文件 I/O） |
| `rss_kb` | 进程 RSS 内存占用 (via `/proc/self/status`) |
| `arena_total` | NodeStore 总槽位数。no-recycle ≥ recycle，差值即无法复用的死槽位 |
| `arena_live` | 解析完成后存活节点数，两版本应一致 |
| `arena_holes` | recycle: 解析完成后 `free_list` 中剩余空洞（通常 0）。no-recycle: 死槽位总数 |

---

## 4. 端到端测试

```bash
cargo run --bin ada2rust <file.adb>
```

输出包含：
- AST dump（解析结果）
- 生成的 Rust 代码（通过 `prettyplease` 格式化）

---

## 5. 手动端到端测试

```bash
cargo run --bin ada2rust <file.adb>
```

输出包含：
- AST dump（解析结果）
- 生成的 Rust 代码（通过 `prettyplease` 格式化）

---

## 6. 测试开发规范

- **Lexer 夹具**: 放在 `crates/lexer/tests/fixtures/`，文件扩展名 `.adb`，内容为 Ada95 代码片段
- **Parser 夹具**: 放在 `crates/parser/tests/fixtures/parse/`，必须是完整编译单元，同步更新 `expected_kinds_for()`
- **性能夹具**: 放在 `crates/parser/tests/fixtures/perf/`，含 `--` 注释标记的语法错误区域
- **测试脚本**: 放在 `crates/parser/tests/scripts/`
- **测试输出**: 所有输出写入 `crates/{crate}/tests/output/` 对应子目录
