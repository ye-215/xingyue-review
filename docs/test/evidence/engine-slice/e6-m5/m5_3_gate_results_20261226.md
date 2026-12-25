# M5-3 存储与平台收口验收记录（2026-12-26）

- 对应计划：`XY-PLAN-014 v1.0（补充 2）` §5 E6-M5 · M5-3
- 被测提交：`618605f`（`refactor(engine): M5-3 收口 store 存储层并清理平台与迁移词典/订阅执行器`）
- 归档 tag：`archive-e6-m5-3-reader-data-and-platform^{}` = `bab8100`（旧 `xy-reader-data`/platform `source_bridge` 等删除前最后提交）
- 环境：Linux x86_64 / 2 核 / `rustc 1.100.1 (20ddd017e 2026-11-25)` / `cargo 1.100.1 (3acc79c0f 2026-11-05)`
- **隔离说明**：全部最终验收在干净 worktree `/tmp/xy-m5-3-clean`（detached HEAD `618605f`）完成，`git status --short` 为空；主工作区并发 UI WIP（`apps/reader-slice/ui/**`、`src/layout.rs`、索引/README/`XY-PLAN-015` 等）未读取、未修改、未回退、未纳入；`tools/engine_fixture.py --check` 所需忽略文件 `corpus/private/unique.json` 仅复制到该 worktree 作输入。
- 构建缓存：根 `/home/user/.cache/xy-m5-target`；切片 `/home/user/.cache/xy-slice-target`（未使用 `/tmp` 作为 target）。

## 1. 命令与结果

| 项目 | 命令 | 结果 | 日志/证据 |
|---|---|---|---|
| 根 workspace fmt | `cargo fmt --all -- --check` | 通过（rc=0） | 主工作区与 clean worktree 均通过（临时日志 `/tmp/m5_3_fmt.log`） |
| 根 workspace 测试 | `cargo test --workspace` | **436 passed / 0 failed / 0 ignored**；**102** 个 test-result 目标；rc=0 | `m5_3_root_test_clean_20261226.log`、`m5_3_test_summary_20261226.txt` |
| 切片 fmt | `cd apps/reader-slice && cargo fmt -- --check` | 通过（rc=0） | 临时日志 `/tmp/m5_3_slice_fmt.log` |
| 切片测试 | `cd apps/reader-slice && cargo test` | **18 passed / 0 failed / 0 ignored**；rc=0 | `m5_3_slice_test_20261226.log` |
| 切片构建 | `cd apps/reader-slice && cargo build` | 成功（rc=0），**0 warning** | `m5_3_slice_build_20261226.log` |
| 引擎门禁 | `python3 tools/engine_gate.py --json` | **v1.3，members=21，errors=0 / warnings=0**；engine_stats：model 100/282、rule 34/400、js 25/323、net 27/303、source 29/378、store 95/508 | `m5_3_engine_gate_20261226.json` |
| 200 源夹具 | `python3 tools/engine_fixture.py --check` | `OK：200 条夹具与重算一致，b1=127`，rc=0 | `m5_3_fixture_20261226.log` |
| UI 门禁 | `python3 tools/ui_gate.py` | 通过：`app.slint=686 行；errors=0 warnings=0` | `m5_3_ui_gate_20261226.log` |
| UI 25 文件哈希 | `sha256sum -c docs/test/evidence/engine-slice/e6-m5/m5_ui_hashes_20261225.txt` | **25/25 OK**，rc=0 | `m5_3_ui_hashes_20261226.log` |
| app 依赖树 | `cargo tree -p xy-reader-app --edges normal` | 内部依赖仅 **`xy-reader-model`**；无实现 crate/旧 crate/环 | `m5_3_cargo_tree_app_20261226.txt` |
| platform 依赖树 | `cargo tree -p xy-reader-platform --edges normal` | 内部依赖仅 **`xy-reader-model`**；无旧 `xy-*` | `m5_3_cargo_tree_platform_20261226.txt` |
| store 依赖树 | `cargo tree -p xy-reader-store --edges normal` | 内部依赖仅 **`xy-reader-model`**（`compat-ports` 未启用） | `m5_3_cargo_tree_store_20261226.txt` |
| schema / 迁移等价 | `bab8100` 平台旧迁移路径 vs HEAD `xy-reader-store` 路径逐文件 `git rev-parse` blob 哈希比较 | `0001`～`0011` + `mod.rs` 共 12 文件全部 **OK**，**differences=0**；无 `0012+` | `m5_3_schema_ui_check_20261226.txt` |
| UI/壳层边界 | `git diff --name-only bab8100..HEAD -- apps/reader-slice/ui apps/reader-slice/src/layout.rs` | **0 行**；`app.slint=686 行` | `m5_3_schema_ui_check_20261226.txt` |
| 旧 crate 清理 | 根 `Cargo.toml` members、目录与源码 grep | 旧 `xy-reader-data` 已移出 members（21 个，含 2 个 spike）；旧 `xy-reader-core/feature/host` 亦不在 members；`crates/xy-reader-data` 不存在；归档 tag 可恢复 | `m5_3_schema_ui_check_20261226.txt`、`archive-e6-m5-3-reader-data-and-platform` |
| 生命周期 / 浏览器占位 | `xy-reader-platform` 单测 | `lifecycle` 2 单测 + `browser` 2 单测通过；`shutdown()` 幂等（重复调用不返回 true） | `m5_3_root_test_clean_20261226.log` |
| 词典 / 订阅新实现 | `xy-reader-rule` 2 单测；`xy-reader-net` feed 2 单测 + `tests/feed_fetch.rs` 4 集成测试 | 全部通过（含相对链接/标题兜底/Image→Article、4xx 不重试安全错误、坏 XML Parse、非 http(s) Unsupported） | `m5_3_root_test_clean_20261226.log`、`m5_3_test_summary_20261226.txt` |

## 2. 与 M5-2 基线对比

| 项 | M5-2（`0a812bc`） | M5-3（`618605f`） | 结论 |
|---|---|---|---|
| 根 workspace 测试 | 424 / 101 目标 | **436 / 102 目标** | 通过，+12（lifecycle 2 + browser 2 + rule dictionary 2 + net feed 单测 2 + net feed_fetch 集成 4）；原 data/platform DB 测试随迁入 store 仍计入 |
| 切片测试 | 18 | **18** | 通过，不下降 |
| 切片构建警告 | 0 | **0** | 通过 |
| `engine_gate` | v1.2，21 members，0/0 | **v1.3，21 members，0/0** | 通过；store 入 `ENGINE_CRATES` 与 G3 矩阵（`store -> {model}`）；G2 允许 store 仅 optional `compat-ports -> xy-text/xy-local` 过渡；G7 允许 app 仅 optional 旧引擎依赖（默认 feature 不含 `test-support`，非 optional 旧依赖报错）；store 两迁移旧文件纳长度棘轮 |
| 引擎 crate 统计 | model 98/282；rule 33/400；js 25/323；net 21/303；source 29/378 | **model 100/282；rule 34/400；js 25/323；net 27/303；source 29/378；store 95/508** | 通过；model +`scope.rs`/词典端口，rule +`dictionary.rs`，net +`feed/` 与集成测试，store 承接旧 data+platform DB/备份/blob/诊断 |
| app / platform / store 内部依赖 | app 仅 model；platform 仍带 source_bridge | **三者 normal 树内部均仅 model** | 通过（store `compat-ports` 可选过渡不计默认面） |
| `ui_gate` / `app.slint` | 686，0/0 | **686，0/0** | 不变 |
| UI 25 文件哈希 | 25/25 OK | **25/25 OK** | UI 零 diff |
| fixture 200 | 200 条，b1=127 | **200 条，b1=127** | 通过 |
| schema | v11，无 `0012+` | **v11，无 `0012+`；迁移 12 文件 blob 全同** | 不变且逐字节一致 |
| 旧 `xy-reader-data` | members 中存在 | **移出 members，归档 tag `archive-e6-m5-3-reader-data-and-platform`@`bab8100`** | 通过 |

## 3. 备份/恢复/清缓存/删书级联/诊断等价说明

- 承接代码为 git mv 级迁移：`xy-reader-data` 源码原样迁入 `xy-reader-store`（`xy_reader_data::` → `crate::`、Cargo/依赖整理），platform 的 `database/`、`backup/`、`blob/`、`diagnostics.rs` 原样迁入 `xy-reader-store`，迁移 `schema` 与 SQL 内容逐文件哈希一致。
- 原 data/platform 的 DB、备份/恢复、清缓存、删书级联、诊断报告单测随迁入 store 并在全量 436 passed 中全部通过；失败路径（恢复失败保留旧值、事务回滚不写半条数据）沿用原逻辑与测试，无逻辑改动，因此相对 M5-0 样例（备份 `schema_version=11`、`datasets=18`、不含 `content_cache_entries`、诊断正文不含章节文本）保持等价，无差异项需登记。
- 保留差异仅限过渡结构：`xy-reader-store::compat` 暂承接原 platform 的排版/本地 TXT 适配（`compat-ports` 可选 feature，M5-4 迁出后删除）；Legacy 桥 `legacy_bridge` 仅留存 `xy-reader-app/test-support` 回退对照（M5-5 删除）；真实外网/自签证书/Windows/Android 本轮未验证（沿用 M5-1 范围，不在 M5-3 变更内）。

## 4. 证据文件

- `m5_3_gate_results_20261226.md`（本文件）
- `m5_3_test_summary_20261226.txt`
- `m5_3_clean_status_20261226.txt`
- `m5_3_root_test_clean_20261226.log`
- `m5_3_slice_build_20261226.log`
- `m5_3_slice_test_20261226.log`
- `m5_3_engine_gate_20261226.json`
- `m5_3_ui_gate_20261226.log`
- `m5_3_ui_hashes_20261226.log`
- `m5_3_fixture_20261226.log`
- `m5_3_cargo_tree_app_20261226.txt`
- `m5_3_cargo_tree_platform_20261226.txt`
- `m5_3_cargo_tree_store_20261226.txt`
- `m5_3_schema_ui_check_20261226.txt`

## 5. 主工作区外部状态（未纳入本轮验收）

- 主工作区仍存在另一会话并发 UI WIP：`apps/reader-slice/ui/**`（`app.slint` 等）、`apps/reader-slice/src/layout.rs`、`00-项目文档总索引.md`、`README.md`、`docs/design/XY-DESIGN-006_*.md`、`docs/guide/XY-OVERVIEW-001_*.md`、未跟踪 `docs/plan/XY-PLAN-015_*.md`、`docs/design/ui-prototype-paper-ink-v2-win.html` 与新 UI 组件；用户已确认 UI WIP 不属于本任务，本轮未触碰、未暂存。
- M5-3 代码提交 `618605f` 后，文档/证据作为单独提交落库（仅暂存本任务文件）。
