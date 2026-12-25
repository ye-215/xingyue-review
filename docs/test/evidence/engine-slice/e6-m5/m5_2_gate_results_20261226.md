# M5-2 应用层合并验收记录（2026-12-26）

- 对应计划：`XY-PLAN-014 v1.0（补充 2）` §5 E6-M5 · M5-2
- 被测提交：`0a812bc`（`refactor(engine): M5-2 合并应用层为 xy-reader-app 并迁移壳层组合根`）
- 归档 tag：`archive-e6-m5-2-core-feature-host^{}` = `89eb312`（`xy-reader-core` / `xy-reader-feature` / `xy-reader-host` 删除前最后提交）
- 环境：Linux x86_64 / 2 核 / `rustc 1.100.1 (20ddd017e 2026-11-25)` / `cargo 1.100.1 (3acc79c0f 2026-11-05)`
- **隔离说明**：全部实测在干净 worktree `/tmp/xy-m5-2-clean`（detached HEAD `0a812bc`）完成；主工作区并发 UI WIP（`apps/reader-slice/ui/**`、`src/layout.rs`）及未提交索引/README 改动未读取、未修改、未回退、未纳入。`tools/engine_fixture.py --check` 所需忽略文件 `corpus/private/unique.json` 仅复制到该 worktree 作输入。
- 构建缓存：根 `/home/user/.cache/xy-m5-target`；切片 `/home/user/.cache/xy-slice-target`（未使用 `/tmp` 作为 target）。

## 1. 命令与结果

| 项目 | 命令 | 结果 | 日志/证据 |
|---|---|---|---|
| 根 workspace fmt | `cargo fmt --all -- --check` | 通过（rc=0） | `/tmp/m52_root_fmt.log`（临时） |
| 根 workspace 测试 | `cargo test --workspace` | **424 passed / 0 failed / 0 ignored**；101 个 test-result 目标 | `m5_2_test_summary_20261226.txt`；`/tmp/m52_root_test.log`（临时） |
| 切片 fmt | `cd apps/reader-slice && cargo fmt -- --check` | 通过（rc=0） | `/tmp/m52_slice_fmt.log`（临时） |
| 切片测试 | `cd apps/reader-slice && cargo test` | **18 passed / 0 failed / 0 ignored** | `m5_2_test_summary_20261226.txt`；`/tmp/m52_slice_test.log`（临时） |
| 切片构建 | `cd apps/reader-slice && cargo build` | 成功（rc=0），**0 warning** | `m5_2_test_summary_20261226.txt`；`/tmp/m52_slice_build.log`（临时） |
| 引擎门禁 | `python3 tools/engine_gate.py --json` | **v1.2，members=21，errors=0 / warnings=0** | `m5_2_engine_gate_20261226.json` |
| UI 门禁 | `python3 tools/ui_gate.py` | 通过：`app.slint=686 行；errors=0 warnings=0` | `m5_2_ui_gate_20261226.log` |
| UI 25 文件哈希 | `sha256sum -c docs/test/evidence/engine-slice/e6-m5/m5_ui_hashes_20261225.txt` | **25/25 OK** | `m5_2_ui_hashes_20261226.log` |
| 200 源夹具 | `python3 tools/engine_fixture.py --check` | `OK：200 条夹具与重算一致，b1=127` | `m5_2_fixture_20261226.log` |
| 应用层依赖树 | `cargo tree -p xy-reader-app --edges normal` | 内部依赖仅 **`xy-reader-model`**；无其他 `xy-*`、无旧 crate、无环 | `m5_2_cargo_tree_app_20261226.txt` |
| schema | 迁移目录与 `git diff` 核对 | **v11**：`0001`～`0011` 共 11 个迁移 + `mod.rs`；无 `0012+`；`071050d..HEAD` 迁移 diff=0 | `m5_2_test_summary_20261226.txt` |
| UI/壳层边界 | `git diff --name-only 071050d..HEAD -- apps/reader-slice/ui` / `src/layout.rs` | **均为 0 个文件**；`app.slint=686 行` | `m5_2_test_summary_20261226.txt` |
| 旧 crate 清理 | 根 `Cargo.toml` members、目录与源码 grep | 旧三 crate 已移出 members（23→**21**，含 2 个 spike）；源码 `xy_reader_core/feature/host` 引用 0；`crates/xy-reader-core|feature|host` 不在 HEAD | `m5_2_test_summary_20261226.txt`；归档 tag `archive-e6-m5-2-core-feature-host` |
| RequestGenerations | `apps/reader-slice/src/async_tasks.rs` 源码核对 | **9 槽**：`search/detail_load/detail_catalog/dictionary/subscription_refresh/home_refresh/switch_candidates/switch_confirm/reader_load`，未改 | 源码 + 切片测试通过 |

## 2. 与 M5-0/M5-1 基线对比

| 项 | M5-1（`91f7596`） | M5-2（`0a812bc`） | 结论 |
|---|---|---|---|
| 根 workspace 测试 | 424 / 105 目标（84 运行 + 21 Doc） | **424 / 101 test-result 目标** | 通过，数量不下降（原 core/feature/host 单测/集成测试迁入 app，doc-test 目标随 crate 合并减少） |
| 切片测试 | 18 | **18** | 通过，不下降 |
| 切片构建警告 | 0 | **0** | 通过 |
| `engine_gate` | 23 members，0/0 | **v1.2，21 members，0/0** | 通过；过渡规则新增 G9（app 默认依赖仅 model） |
| 引擎 crate 统计 | model 97/282；rule 33/400；js 25/323；net 21/303；source 29/378 | **model 98/282**；rule 33/400；js 25/323；net 21/303；source 29/378 | 通过；仅 model +1 文件（`DataError`/`ChapterSourceAdapter` 上移） |
| `xy-reader-app` 内部依赖 | 无 app | **仅 `xy-reader-model`** | 通过（G9） |
| `ui_gate` / `app.slint` | 686，0/0 | **686，0/0** | 不变 |
| UI 25 文件哈希 | 25/25 OK | **25/25 OK** | UI 零 diff |
| fixture 200 | 200 条，b1=127 | **200 条，b1=127** | 通过 |
| schema | v11，无 `0012+` | **v11，无 `0012+`** | 不变 |
| 旧三 crate | members 中存在 | **移除并打归档 tag** | 通过 |

## 3. 证据文件

- `m5_2_gate_results_20261226.md`（本文件）
- `m5_2_test_summary_20261226.txt`
- `m5_2_engine_gate_20261226.json`
- `m5_2_ui_gate_20261226.log`
- `m5_2_ui_hashes_20261226.log`
- `m5_2_fixture_20261226.log`
- `m5_2_cargo_tree_app_20261226.txt`

## 4. 主工作区外部状态（未纳入本轮验收）

- 主工作区仍存在另一会话并发 UI WIP：`apps/reader-slice/src/layout.rs`、`apps/reader-slice/ui/**`（`app.slint` 已 704 行）及未跟踪组件；用户已确认 UI WIP 不属于本任务（`g0a_readiness_20261226.*` 记录），本轮未触碰。
- 主工作区 `00-项目文档总索引.md`、`README.md` 显示既有未提交修改，非本任务本轮修改，提交 M5-2 文档时单独暂存 M5-2 相关文件。