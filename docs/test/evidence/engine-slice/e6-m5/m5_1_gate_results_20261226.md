# M5-1 全量验收记录（2026-12-26）

- 对应计划：`XY-PLAN-014 v1.0（补充 2）` §5 M5-1 动作 4/5
- 被测提交：`91f7596`（`fix(engine): 修复真实书源兼容缺口并补回归测试`）
- 环境：Linux x86_64 / 2 核 / `rustc 1.100.1 (20ddd017e 2026-11-25)` / `cargo 1.100.1 (3acc79c0f 2026-11-05)`
- **隔离说明**：全部实测在干净 worktree `/tmp/xy-m5-clean`（detached HEAD `91f7596`）完成；主工作区并发 UI WIP 未读取/回退/修改/纳入。`tools/engine_fixture.py --check` 所需的本地忽略文件 `corpus/private/unique.json` 仅复制到该 worktree 作输入，不改仓库内容。
- 资源备注：首次在 `/tmp` 内构建导致 overlay 9.8G 写满、链接器 `ld signal 7 (Bus error)`；清理 `/tmp/xy-m5-clean/target` 并把 `CARGO_TARGET_DIR` 放到 `/home/user/.cache/` 后重跑，以下均为重跑后的最终结果，非代码失败。

## 1. 命令与结果

| 项目 | 命令 | 结果 | 日志/证据 |
|---|---|---|---|
| 根 workspace fmt | `cargo fmt --all -- --check` | 通过（rc=0） | `/tmp/m5_root_fmt.log`（临时） |
| 根 workspace 测试 | `cargo test --workspace` | **424 passed / 0 failed / 0 ignored**；84 个 Running + 21 个 Doc-tests = 105 目标 | `/tmp/m5_root_test.log`（临时） |
| 切片 fmt | `cd apps/reader-slice && cargo fmt -- --check` | 通过（rc=0） | `/tmp/m5_slice_fmt.log`（临时） |
| 切片测试 | `cd apps/reader-slice && cargo test` | **18 passed / 0 failed / 0 ignored** | `/tmp/m5_slice_test.log`（临时） |
| 切片构建 | `cd apps/reader-slice && cargo build` | 成功（rc=0），无 warning | `/tmp/m5_slice_build.log`（临时） |
| 引擎门禁 | `python3 tools/engine_gate.py --json` | **errors=0 / warnings=0**；members=23 | `m5_1_engine_gate_20261226.json` |
| UI 门禁 | `python3 tools/ui_gate.py` | 通过：`app.slint=686 行；errors=0 warnings=0` | `m5_1_ui_gate_20261226.log` |
| 200 源夹具 | `python3 tools/engine_fixture.py --check` | `OK：200 条夹具与重算一致，b1=127` | `/tmp/m5_fixture.log`（临时） |
| schema | 迁移目录与 `migrations/mod.rs` 核对 | **v11**：`0001`～`0011` 共 11 个迁移；无 `0012+`；`7b52ecd..91f7596` 未改 `xy-reader-platform`/`xy-reader-data`/`xy-reader-feature`/`xy-reader-host/src` | `git diff --stat 7b52ecd..91f7596 -- ...` |
| UI 文件哈希 | `sha256sum -c docs/test/evidence/engine-slice/e6-m5/m5_ui_hashes_20261225.txt` | 25 个文件全部 `OK`；`app.slint` 686 行 | `m5_ui_hashes_20261225.txt` |
| 备份/恢复/诊断样例 | 哈希比对 + 根测试中维护/诊断/清缓存/书架级联用例 | 样例 SHA-256 仍为 `f44fd9e5...a3ac5d`；`e_basic_maintenance`、`n_export_diagnostics`、`p_bookshelf_groups`、`q_cache_maintenance` 全过 | `m5_backup_restore_diag_sample_20261225.txt`；根测试日志 |

## 2. 与 M5-0 基线对比

| 项 | M5-0 基线 | M5-1（`91f7596`） | 结论 |
|---|---|---|---|
| 根 workspace 测试 | 419 / 105 目标 | **424 / 105 目标**（+5，来自 `91f7596` 回归测试） | 通过，不下降 |
| 切片测试 | 18 | **18** | 通过，不下降 |
| `engine_gate` | 23 members，errors=0 | **23 members，errors=0 / warnings=0** | 通过 |
| 引擎 crate 统计 | model 97/282；rule 33/368；js 25/300；net 21/303；source 29/378 | model 97/282；rule 33/**400**；js 25/**323**；net 21/303；source 29/378 | 通过；均 ≤400 门禁上限 |
| `ui_gate` / `app.slint` | 686，0/0 | **686，0/0** | 不变 |
| UI 25 文件哈希 | 通过 | **25/25 OK** | UI 零 diff（提交范围 `7b52ecd..91f7596` 对 `apps/reader-slice` 无改动） |
| fixture 200 | 200 条，b1=127 | **200 条，b1=127** | 通过 |
| schema | v11，无 `0012+` | **v11，无 `0012+`** | 不变 |

## 3. 主工作区外部阻塞（未纳入本轮）

- 主工作区仍存在另一会话并发 UI WIP：`apps/reader-slice/src/layout.rs`、`apps/reader-slice/ui/**` 多文件修改，未跟踪 `components/AppTopBar.slint`、`components/PaperControls.slint`、`docs/design/ui-prototype-paper-ink-v2-win.html`；本轮未读取/回退/修改/提交，按 M5-0 口径单列为外部阻塞。
- M5-2 动工前仍需用户确认该 WIP 不属于本任务或已另行处置。