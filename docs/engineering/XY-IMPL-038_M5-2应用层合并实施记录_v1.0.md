# XY-IMPL-038：E6-M5-2 应用层合并实施记录 v1.0

> 日期：2026-12-26｜阶段：`XY-PLAN-014 §5 E6-M5-2`（`XY-PLAN-013` M5 子集）｜状态：✅ M5-2 代码/测试/证据/文档完成，**待用户确认后进入 M5-3**
> 依据：`XY-PLAN-014 v1.0（补充 2）` §5 M5-2、§6.2.1 `M5-2-a`；`XY-ARCH-005 v1.2 §8.1`；`XY-ARCH-008 v1.0`；`XY-SPEC-003 v1.5 §2.12/§2.13`。
> 被测提交：`0a812bc`（`refactor(engine): M5-2 合并应用层为 xy-reader-app 并迁移壳层组合根`）；归档 tag：`archive-e6-m5-2-core-feature-host^{}` = `89eb312`。
> 约束：不改 `apps/reader-slice/ui/**`、不改 UI 行为/路由/浮层、不改数据库 schema（仍 v11、无 `0012+` 迁移）、`RequestGenerations` 9 槽与 Reader 异步边界保持不变。
> 证据：`docs/test/evidence/engine-slice/e6-m5/m5_2_*`。

## 1. 实施范围与目标

- 将 `xy-reader-core` 剩余用例、`xy-reader-feature` 状态机与 `xy-reader-host` 应用门面/路由器合并为 **`crates/xy-reader-app`**。
- `xy-reader-app` 默认正常依赖**只允许** `xy-reader-model`（模型/端口/错误），不依赖 `data/platform/rule/js/net/source` 等实现 crate，不依赖旧 `xy-*`，无环。
- 具体存储、平台与新引擎实现由**壳层组合根** `apps/reader-slice/src/composition/` 装配，经 `ReaderAppParts` 注入应用层；应用层不感知实现类型。
- 原 `xy-reader-core/feature/host` 从根 workspace members 移出并归档，旧提交永久可由归档 tag 找回。
- 本次同时覆盖计划 M5-2 动作 1 中“吸收 `xy-domain` 被新基线仍使用的类型”：新基线模型/端口已归 `xy-reader-model`，`xy-reader-app`、`xy-reader-model`、`xy-reader-data` 均不引用 `xy-domain`；旧 `xy-domain` 剩余引用仅在 `xy-reader-platform/src/source_bridge/` 旧适配中，随 M5-3 去 `source_bridge`、M5-5 删旧 crate 退场，不引入应用层。

## 2. 结构与依赖变化

### 2.1 新建 `crates/xy-reader-app`（根 members 23 → 21）

- `src/` 根级模块迁入原 `xy-reader-core` 剩余用例域：`cache / dictionary / explore / library / reader / search / settings / shared / source / subscription / time`；`lib.rs` 保留原 core 全部公开 re-export，并新增应用层导出（`DataError`、`ChapterSourceAdapter`、Feature 状态/任务类型、`HostError`、`EngineBackend`、`ReaderAppParts`、`HostChapterSourceRouter`、`HostFixtureOptions`、`ReaderSliceHost`、`SummaryMaintenance` 等）。
- 原 `xy-reader-feature` 全部模块迁入 `src/features/`（私有模块，根级 re-export 所有 Feature/State/Task 类型）；内部 `xy_reader_core::` 统一改 `crate::`。
- 原 `xy-reader-host` 应用门面拆分为 `src/host.rs`（351 行，`ReaderSliceHost` 门面）与 `src/assemble.rs`（257 行，`ReaderAppParts` + `assemble` 组装 Feature）；路由器 `chapter_router.rs` / `composite_discovery.rs` / `feed_router.rs` 与 `engine_backend.rs` / `error.rs` 位于 app 根模块。
- `ReaderSliceHost::from_parts(ReaderAppParts)` 改为**端口注入**：宿主字段改为 `clock / local_date / app_settings_repo / books / chapters / summary` 端口 + 各 Feature 状态 + `fixture_options / app_version`；`ensure_sample_book()` 改走 `BookRepository::list_bookshelf/upsert_book` 与 `ChapterRepository::replace_chapters`；`ensure_local_date_summaries()` 改走 `SummaryMaintenance::rebuild_all_summaries()`。
- `HostError` 增加 `Reading(#[from] ReadingError)`，保留 `Data(#[from] DataError)` 与 `Layout / Source / Settings` 映射。
- `test-support` 为可选 feature（`default = []`）：启用 `data/platform/rule/js/net/source` + `url/regex` 可选依赖，承载过渡装配 `src/test_support/`（`bootstrap.rs` 624 行、`native_source/`、`engine_adapters/`、`dictionary_router.rs`）与原 Host 集成测试；默认构建不启用，因此默认正常依赖面仍只有 `xy-reader-model`。
- `examples/e3_ajax_bench.rs` 随迁入 app，Cargo 声明 `required-features = ["test-support"]`；原 host `s3_diff.rs` 不进入新基线，只在归档 tag 中保留（M5-5 删除旧 crate 时一并退场）。

### 2.2 模型上移与 data/platform 依赖改向

- `DataError`、`ChapterSourceAdapter` 上移 `xy-reader-model`（`src/error.rs`、`src/reader/ports/chapter_source_adapter.rs`）；`xy-reader-data` 旧文件改重导出以保持原调用面。
- `SOURCE_PIN_BASE` 上移 `xy-reader-model/src/explore/mod.rs`，core/app、data 统一引用模型，不再在用例层重复定义。
- `xy-reader-data`、`xy-reader-platform` 的 Cargo 依赖由 `xy-reader-core` 改为 `xy-reader-model`，源码 `xy_reader_core` 全局替换为 `xy_reader_model`；实现层继续只针对模型/端口。

### 2.3 壳层组合根 `apps/reader-slice/src/composition/`

- 新增 `mod.rs`、`bootstrap.rs`（381 行）、`dictionary_router.rs`、`engine_adapters/`、`native_source/`（共 9 个 `.rs`），复制过渡装配逻辑并转换为生产组合根，只导出 `composition::open_with_viewport_and_fixture_options(...)`；移除 `test_store` 赋值和未使用的 open/内存测试装配函数。
- `apps/reader-slice/Cargo.toml` 改依赖 `xy-reader-app`、`xy-reader-data`、`xy-reader-platform`、`xy-reader-model`、`xy-reader-rule`、`xy-reader-js`、`xy-reader-net`、`xy-reader-source` 及 `thiserror/serde_json/url/regex`；移除 `xy-reader-core/feature/host`。
- `apps/reader-slice/src/**`（除 `layout.rs` 与 `ui/**`）旧导入改 `xy_reader_app`；`main.rs` 声明 `mod composition;` 并调用壳层组合根；`async_tasks.rs` 未改（`RequestGenerations` 9 槽原样）。

### 2.4 归档与门禁过渡

- 删除 `crates/xy-reader-core`、`crates/xy-reader-feature`、`crates/xy-reader-host` 并移出根 `Cargo.toml` members（现 21 个，含 2 个 spike）；删除前在 `89eb312` 创建 annotated tag **`archive-e6-m5-2-core-feature-host`**。
- `tools/engine_gate.py` 升 **v1.2**：`xy-reader-app` 纳入 G1 白名单与 G8 member 检查，新增 **G9** 校验其默认（非 optional）正常依赖内部 crate 仅 `xy-reader-model`；G7 carriers 去 host 保留 `xy-reader-platform`；壳层组合根允许依赖 `xy-reader-platform`，仍禁止旧引擎/`xy-text`。
- `tools/ui_gate.py` 过渡更新：仍禁 `xy-text`；允许 `xy_reader_platform` 仅出现在 `src/composition/` 组合根，UI/bindings/shell 等其余目录仍禁止直接引用；`app.slint` 行数上限、颜色/字号 token、`let _ =` 吞错、`#![allow(dead_code)]` 规则不变。

## 3. 测试迁移与验收结果（2026-12-26 实跑，干净 worktree）

- 验收隔离：干净 worktree `/tmp/xy-m5-2-clean`（detached `0a812bc`）；主工作区并发 UI WIP 不属于本任务（用户已确认，记录在 `g0a_readiness_20261226.*`），未读取/修改/纳入。
- 测试迁移：原 Host 集成测试 26 个文件 + `tests/common/mod.rs` 全部迁到 `crates/xy-reader-app/tests/`，导入统一 `xy_reader_app`；原 core/feature 单测随模块迁入 app。根测试数保持 **424**，不下降。
- 归档核对：`crates` 与 `apps/reader-slice` 源码 grep `xy_reader_host|xy_reader_feature|xy_reader_core` 命中 **0**；根 `Cargo.toml` 中旧三 crate 成员命中 **0**；`Cargo.lock` 无旧三包。

| 检查 | 结果 | 证据 |
|---|---|---|
| `cargo test --workspace` | **424 passed / 0 failed / 0 ignored**；101 test-result 目标 | `m5_2_gate_results_20261226.md`、`m5_2_test_summary_20261226.txt` |
| `cd apps/reader-slice && cargo test` | **18 passed / 0 failed / 0 ignored** | 同上 |
| `cd apps/reader-slice && cargo build` | 成功，**0 warning** | 同上 |
| `cargo fmt --all -- --check`；切片 `cargo fmt -- --check` | 均通过（rc=0） | 同上 |
| `python3 tools/engine_gate.py --json` | **v1.2，members=21，errors=0 / warnings=0**；engine stats：model 98/282、rule 33/400、js 25/323、net 21/303、source 29/378 | `m5_2_engine_gate_20261226.json` |
| `cargo tree -p xy-reader-app --edges normal` | 内部依赖仅 `xy-reader-model`；无其他 `xy-*` / 旧 crate / 环 | `m5_2_cargo_tree_app_20261226.txt` |
| `python3 tools/ui_gate.py` | **app.slint=686 行；errors=0 warnings=0** | `m5_2_ui_gate_20261226.log` |
| UI 25 文件哈希 | **25/25 OK** | `m5_2_ui_hashes_20261226.log` |
| `git diff --name-only 071050d..HEAD -- apps/reader-slice/ui` / `src/layout.rs` | **均 0 个文件** | `m5_2_gate_results_20261226.md` |
| `RequestGenerations` | `async_tasks.rs` 未改，仍 **9 槽**（含 `reader_load`）且独立递增 | 源码 + 切片测试 |
| `python3 tools/engine_fixture.py --check` | `OK：200 条夹具与重算一致，b1=127` | `m5_2_fixture_20261226.log` |
| schema | **v11**：`0001`～`0011` 共 11 个迁移；无 `0012+`；迁移 diff=0 | `m5_2_gate_results_20261226.md` |

## 4. M5-2 核查项对照

- [x] `cargo tree -p xy-reader-app --edges normal` 内部依赖仅 `xy-reader-model`（无实现 crate、无旧 `xy-*`、无环）；`engine_gate` G9 锁定默认非 optional 依赖。
- [x] 各原 crate 单测全部迁移/通过，测试数不下降：根 **424**（与 M5-1 相同）；切片 **18**；`cargo test --workspace` 全绿。
- [x] `RequestGenerations` 仍 9 槽（含 `reader_load`）且独立递增；快速切章/重试/换源后打开丢弃过期结果、失败保留旧章旧进度由既有 Host/切片测试回归通过，`async_tasks.rs` 未改。
- [x] `apps/reader-slice` 构建成功且 **18 项测试**通过；`apps/reader-slice/ui` diff 为空；`layout.rs` diff 为空；`app.slint=686`；`ui_gate` 通过。
- [x] `xy-reader-core`/`feature`/`host` 已移出 members（23→21）并有归档 tag `archive-e6-m5-2-core-feature-host`@`89eb312` 与迁移记录（本文件）；无新增 schema/迁移；`engine_gate` 过渡规则通过。

## 5. 已知限制与后续边界

1. **过渡装配**：`test-support` 仍携带基于旧 `source_bridge`/`EngineBackend::Legacy` 的测试/过渡装配与依赖；默认构建不启用，不构成 app 默认依赖。M5-3 收口 `platform/source_bridge`、M5-5 删除旧引擎时会继续清理。
2. **壳层依赖**：组合根暂由 `apps/reader-slice/src/composition/` 承担，因此壳层 Cargo 暂直接依赖 `data/platform` 与新引擎实现 crate；`ui_gate` 只允许组合根引用 `xy_reader_platform`，UI/bindings 其他目录仍禁止。M5-6 壳改名/`xy-doctor` 时再收口目录命名。
3. **UI WIP 隔离**：主工作区存在另一会话并发 UI WIP（`apps/reader-slice/ui/**`、`src/layout.rs`、`app.slint` 704 行），不属于本任务，本轮验收使用不含该 WIP 的干净 worktree 保持 686 基线。
4. **M5-2 退出条件**：核查全部勾选、代码/测试/证据/文档已落库；按计划“全勾选 + 用户确认”，**等待用户确认后再进入 M5-3**，不把 M5-3 视为已启动。

## 6. 证据与文档同步

- 证据目录：`docs/test/evidence/engine-slice/e6-m5/m5_2_gate_results_20261226.md`、`m5_2_test_summary_20261226.txt`、`m5_2_engine_gate_20261226.json`、`m5_2_ui_gate_20261226.log`、`m5_2_ui_hashes_20261226.log`、`m5_2_fixture_20261226.log`、`m5_2_cargo_tree_app_20261226.txt`。
- 文档同步：`XY-PLAN-014` M5-2 核查/§6.2.1/§12/§13；`XY-ARCH-005 §8.1`；`XY-ARCH-008`（名称与依赖映射，不改 UI 原则/页面）；`XY-SPEC-003 §2.12/§2.13` 应用层载体说明。
- 提交：代码与门禁 `0a812bc`；文档/证据单独提交（仅暂存本任务文件，不纳入主工作区并发 UI WIP 与既有索引/README 修改）。

## 7. 下一步

- 等待用户确认 M5-2 完成；确认后进入 **M5-3 存储与平台收口**：新建 `xy-reader-store`（`xy-reader-data` + platform DB/备份/诊断迁入，schema v11 与迁移序列不变）、`platform` 去 `source_bridge`、迁词典/订阅解析到新引擎、加 `lifecycle.rs` 驱动 `AppScope`、`browser/` 接口与降级占位；写 `XY-IMPL-039`。