# M5 前基线快照（E6-M5-0，2026-12-25）

- 对应计划：`XY-PLAN-014 v1.0（补充 2）` §5 M5-0 动作 3
- 基线提交：`fc90a85`（E6-M5-0 文档提交前 HEAD；M5-0 文档提交在其后，不改变代码/UI/数据）
- 采集环境：Linux（云主机），`rustc 1.100.1 (20ddd017e 2026-11-25)`，`cargo 1.100.1 (3acc79c0f 2026-11-05)`；采集时间 2026-12-25 23:20–23:55（UTC+8）
- **工作区隔离说明**：M5-0 执行期间，主工作区 `/home/user/Doubao/chats/38461405970773506` 出现另一会话并发进行的 UI 改造 WIP（自 23:26 起持续变化，覆盖 `apps/reader-slice/ui/**` 多数页面与 `src/layout.rs`，新增未跟踪 `components/AppTopBar.slint`/`PaperControls.slint` 等；其中一次 `theme.slint` 解析失败）。该 WIP 不属于本轮、未读取/回退/修改或纳入任何 M5 提交。为在不触碰用户 WIP 的前提下取得干净 M5 基线，以下全部实测在 `git worktree add --detach /tmp/xy-m5-clean fc90a85` 中完成（干净 worktree 无 UI/代码改动），随后回主仓库只落 M5 文档与证据。

## 1. 测试与构建

| 项目 | 命令 | 结果 | 备注 |
|---|---|---|---|
| 根 workspace 测试 | `cargo test --workspace` | **419 passed / 0 failed / 0 ignored**；105 个测试目标（84 `Running` + 21 `Doc-tests`） | 干净 worktree；日志 `/tmp/m5_root_test.log`（临时） |
| 切片测试 | `cd apps/reader-slice && cargo test` | **18 passed / 0 failed / 0 ignored** | 干净 worktree；日志 `/tmp/m5_slice_test_clean.log` |
| 切片构建 | `cd apps/reader-slice && cargo build` | 成功（rc=0） | 干净 worktree（首次冷编译 1m06s） |
| 根 fmt | `cargo fmt --all -- --check` | 通过（rc=0） | 干净 worktree；临时快照脚本已移除后复跑 |
| 切片 fmt | `cd apps/reader-slice && cargo fmt -- --check` | 通过（rc=0） | 干净 worktree |
| 引擎门禁 | `python3 tools/engine_gate.py --json` | **errors=0 / warnings=0**；members=23 | 详见 §2 |
| UI 门禁 | `python3 tools/ui_gate.py` | 通过：`app.slint=686 行；errors=0 warnings=0` | 干净 worktree；主工作区并发 UI WIP 不参与本基线 |
| 200 源夹具 | `python3 tools/engine_fixture.py --check` | `OK：200 条夹具与重算一致，b1=127` | 干净 worktree |
| schema | 迁移序列与代码核对 | **v11**：`0001`～`0011` 共 11 个迁移；无 `0012+` | `crates/xy-reader-platform/src/database/migrations/mod.rs` 登记 `0011_normalize_book_groups` |

## 2. 引擎 crate 统计（`engine_gate.py --json`）

| crate | `.rs` 文件数 | 最大文件行数 |
|---|---|---|
| `xy-reader-model` | 97 | 282 |
| `xy-reader-rule` | 33 | 368 |
| `xy-reader-js` | 25 | 300 |
| `xy-reader-net` | 21 | 303 |
| `xy-reader-source` | 29 | 378 |

根 Cargo workspace 成员 23 个：11 个旧成员（`xy-domain/storage/net/rule/js/source/cli/text/local/render/reader`）+ 10 个 `xy-reader-*`（`core/model/rule/js/net/data/platform/feature/host/source`）+ 2 个 `spikes/*`（`s3-render`、`s4-local-books`）；`apps/reader-slice` 为独立 workspace，未直接依赖旧引擎。

## 3. UI 文件哈希（干净基线）

- 文件：`docs/test/evidence/engine-slice/e6-m5/m5_ui_hashes_20261225.txt`（25 个文件，`sha256sum` 格式；清单自身 SHA-256：`1afcff60d0dbae7ccacd5686daa50e3780199162b307c5a8e9908b69fafe3477`）
- 关键文件：`apps/reader-slice/ui/app.slint` = `9dae8baabd9a7327c8819b730578b281575ab7d43bd56252a4a63261ad0afd32`（686 行）；`theme.slint` = `ba36dd00ae4a2e4f840ec8e6a82a0eed14e470f1813677827464f90de65684ba`。
- 验证口径：M5-1～M5-5 前后对比该清单与 `ui_gate`；M5-6 改名 `apps/reader-desktop` 时清单相对路径按新目录等价核对（UI 内容不变）。

## 4. 备份 / 恢复 / 诊断样例（实测输出）

- 文件：`docs/test/evidence/engine-slice/e6-m5/m5_backup_restore_diag_sample_20261225.txt`（SHA-256：`f44fd9e577f7f4810ec6711354874c0bc1457cd22449dff20f60f59897a3ac5d`）
- 生成方式：在干净 worktree 临时测试（未提交）中用 `ReaderSliceHost::open_in_memory` 播入 1 本书/2 章，调用 `maintenance_mut().export_backup`、`request_restore`/`confirm_restore`、`export_diagnostics`，打印真实返回值与诊断正文；临时测试完成后已删除，不影响仓库。
- 结果摘要：
  - 备份 `backup-1000`：`format_version=1`、`schema_version=11`、`datasets=18`、文件 `3053` 字节；**不含** `content_cache_entries`（`BACKUP_HAS_CONTENT_CACHE=false`）。
  - 恢复：待确认/确认备份 ID 一致，恢复 `schema=11`、`datasets=18`、书籍数 `1`；恢复后默认字号 `17`。
  - 诊断：版本 `0.1.0`、`schema v11`、书籍 1/章节 2、最近备份 `backup-1000 · schema v11 · 18 个数据集`，正文不含章节文本。

## 5. 依赖图（`cargo tree` 原始文件）

- `m5_cargo_tree_platform_20261225.txt`（SHA-256：`6d66bd742cf9e073378d6d784cd31f8e8c9f957f9ed6e782106f7ca4d370ec53`）：`xy-reader-platform` 直接依赖旧 `xy-domain/js/local/net/rule/source/text` 7 项 + 新 `xy-reader-core/data`；传递依赖中含 `xy-storage`（经 `xy-reader-core`/旧 domain 链）。
- `m5_cargo_tree_host_20261225.txt`（SHA-256：`4de32e6a08c6515b058e1132e84610f60726b51ce9205ab4cc5ce98f70dcd9b9`）：`xy-reader-host` 直接依赖 5 个新引擎 crate + 5 个新基线 crate（core/data/feature/platform）+ 旧 `xy-domain`；`xy-js`/`xy-rule` 仅 `legacy-engine` 可选，不在默认树中；旧 `xy-source/net/rule/js/text/local` 经 platform 传递进入。
- 命令：`cargo tree -p xy-reader-platform --edges normal`、`cargo tree -p xy-reader-host --edges normal`（在干净 worktree，路径已规范为 `<repo>`）。

## 6. 旧 crate 引用盘点

- 文件：`docs/test/evidence/engine-slice/e6-m5/m5_legacy_crate_inventory_20261225.md`（SHA-256：`857c4967a85b6a46b4a0f8c151688e3bfb9d11555cf635c26436fa7390eb8bea`）
- 覆盖：根 23 个成员与 `apps/reader-slice` 直接依赖、`source_bridge` 两处真实实现（`RealDictionaryExecutor`、`RealFeedFetch`）、平台 `text_layout.rs`/`local/txt.rs`、Host `bootstrap.rs`/`engine_backend.rs`/`s3_diff.rs`、旧名注释/线程名清单、每一步迁移与退场命令。

## 7. `concurrent_rate` 口径

- `book_sources.concurrent_rate`：迁移 `0001` 为 `INTEGER`，`BookSource` 模型为 `Option<i64>`，导入适配用 `int_field`；M5 保持现状，**不做类型迁移**。
- `subscriptions.concurrent_rate`：迁移 `0005` 为 `TEXT`，当前无新基线模型使用；保持现状，**不做类型迁移**。
- 结论已写入 `XY-SPEC-006 v1.0（补充）` 与 `XY-SPEC-007 v2.1（补充）`：1.0 全程 schema v11、无 `0012+`；未来若需统一/支持字符串并发率，另立 ADR 与计划。

## 8. M5 前基线核对结论

- 测试/构建/fmt/门禁/夹具/schema 与 `XY-PLAN-014` 事实基线一致（419 / 18 / 23 members / `app.slint=686` / schema v11 / 200 源 OK）。
- **无生产代码/UI 改动纳入本轮**；主工作区并发 UI WIP 已隔离、未回退、未修改、未提交（提交前以 `git diff --name-only` 核对，仅暂存 M5 文档/证据）。
- 结论：M5-0 基线冻结**通过**；M5-1 以 `pre-e6-m5` tag（指向 M5-0 文档提交）为回退点，执行真实外网 R-1、Native-only S-7 与 G0-A 判定。