# 性能测试

## Arena 回收策略对比

必须用 `-p parser` 指定包，避免工作区 feature unification 干扰。

```bash
# Debug: 回收版（默认，free_list 重用 index）
PERF_COMBINE=100 cargo test -p parser --test performance_test -- --exact performance_test_repeated

# Debug: 不回收版（每次 add 追加，不重用）
PERF_COMBINE=100 cargo test -p parser --test performance_test --no-default-features -- --exact performance_test_repeated

# Release: 回收版
PERF_COMBINE=500 cargo test -p parser --test performance_test --release -- --exact performance_test_repeated

# Release: 不回收版
PERF_COMBINE=500 cargo test -p parser --test performance_test --release --no-default-features -- --exact performance_test_repeated

# 单文件测试（自定义迭代次数）
PERF_REPEAT=10 cargo test -p parser --test performance_test -- --exact performance_test
```

输出路径:
- 单文件: `crates/parser/tests/output/perf/single/{debug,release}/{recycle-nodes,no-recycle}/`
- 合并:   `crates/parser/tests/output/perf/combined/{debug,release}/{recycle-nodes,no-recycle}/`

## 一键脚本

```bash
# Debug 100x（默认）
./crates/parser/tests/scripts/perf.sh

# Debug 100x + Release 500x
RELEASE=1 ./crates/parser/tests/scripts/perf.sh

# 仅 Release
RELEASE_ONLY=1 ./crates/parser/tests/scripts/perf.sh

# 自定义参数
PERF_COMBINE_DEBUG=200 PERF_COMBINE_RELEASE=1000 RELEASE=1 ./crates/parser/tests/scripts/perf.sh
```

报告自动生成到 `crates/parser/tests/output/perf/reports/performance-report-{date}.md`

## 测试用例

| 文件 | 说明 | 行数 |
|------|------|------|
| `aggregate_heavy.adb` | 密集型聚合类型，几乎无 scope_abort | ~364 |
| `complex_churn.adb` | 重度错误恢复，大量 scope_abort | ~284 |
| `comprehensive_demo.adb` | 综合混合：声明、语句、表达式 | ~886 |
| `error_frequent.adb` | 频繁小错误（多次 resync） | ~340 |
| `large_valid.adb` | 大量合法类型/子程序（基线） | ~590 |

## 重复合并测试

将同一份代码重复 N 次（每次重命名子程序名），包裹在一个外层过程中一次解析，模拟中大型项目的错误累积效应。

- Debug 默认合并 100 次
- Release 默认合并 500 次

生成的合并源码保留为 `output/perf/combined/{debug,release}/{mode}/*.combined.adb` 以供检查。

## 关键指标解读

- **elapsed_ms**: 解析耗时
- **rss_kb**: 进程 RSS 内存占用
- **arena_total**: NodeStore 总槽位数，no-recycle >= recycle（差量 = 无法复用的死槽位）
- **arena_live**: 解析完成后在语法树中存活的节点数，两版本应一致
- **arena_holes**: 回收版解析完成后的空洞数（通常为 0）；不回收版则为死槽位总数
