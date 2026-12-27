# 00 基线、依据与环境（UI 改造后端闭环与垂直切片复核）

- 排查计划：`XY-PLAN-017 v1.0`（`2274661` 记录）
- 执行日期：2026-12-27（Asia/Shanghai）
- 执行主机：当前 4 GiB 云主机（2 vCPU / 3.9 GiB 内存 / 无 swap）
- 排查分支：`task/ui-backend-audit-a`（从 `main 2274661` 创建，只写排查证据，不改业务代码/UI/schema）
- 本次检查点：阶段 0（基线冻结与清单）+ VS-01/VS-02 校准试点

## 1. 基线

| 项 | 值 |
|---|---|
| 远端 / 本地 `main` | `2274661b23cdd8d1eb94c2293cc8d0f67eefb596`（`docs(plan): 记录 XY-PLAN-017 垂直切片与 UI 后端闭环排查方案`） |
| 代码事实基线 | 等价 `61f9e3a`；`2274661` 仅新增 `XY-PLAN-017` 文档与总索引/README 更新，无代码、UI、schema 变化 |
| 桌面壳 | `apps/reader-desktop`（包/二进制 `xingyue-reader-desktop`；旧 `apps/reader-slice` 仅历史） |
| 诊断壳 | `apps/xy-doctor` |
| 引擎 crate | 11 个 `xy-reader-*` |
| schema | v11（无 `0012+`） |

关键基线文件 SHA-256 见 `host-a/baseline_sha256_20261227.txt`。

## 2. 文档依据

- 计划与本方案：`XY-PLAN-017`、`XY-PLAN-016`、`XY-PLAN-015`、`XY-PLAN-014`、`XY-OVERVIEW-001 v1.7`
- 切片记录：`XY-ARCH-006 v1.0`、`XY-IMPL-001 v1.2`（VS-01）、`XY-IMPL-002 v1.0`（VS-02）
- 架构/契约/设计：`XY-ARCH-005 v1.2`、`XY-ARCH-007 v2.0`、`XY-ARCH-008 v1.0`、`XY-SPEC-002 v0.3`、`XY-SPEC-003 v1.5`、`XY-SPEC-004`、`XY-DESIGN-006`
- UI 改造实施：`XY-IMPL-020`、`XY-IMPL-040`～`052`、`XY-IMPL-053/054`
- M5 路径变化：`XY-IMPL-055/056/057`

## 3. 当前路径与历史记录映射

| 历史记录（VS-01/02 记录原文） | 当前实现路径 |
|---|---|
| `crates/xy-reader-core`、`xy-reader-feature`、`xy-reader-host` | 合并为 `crates/xy-reader-app`（模型/端口在 `xy-reader-model`） |
| `crates/xy-reader-data`、Platform 的 SQLite/文件实现 | `crates/xy-reader-store`（`SqliteReaderStore`、`FileBlobStore`、设置/正文仓储） |
| `crates/xy-reader-platform` 的 `TextChapterLayout` | `crates/xy-reader-text`（`TextChapterLayout` 等） |
| `apps/reader-slice` | 已改名为 `apps/reader-desktop`；UI 49 文件内容一致后再经 UI 改造迭代 |
| `0001_reader_slice_baseline`、`0002_create_app_settings` | 已演进至 schema v11；当前设置键仍为 `app_settings("reader.settings")`，阅读正文缓存键/schema 维持 |

> 旧实现记录作为切片验收/行为依据；旧路径和旧 crate 名不作为当前缺陷。`XY-IMPL-001/002` 中的旧路径、字体族名与主题名属于历史口径，需在最终文档同步项中单独评估。

## 4. 阶段 0 机械盘点结果

### 4.1 Slint 回调与 Rust Binder 注册

脚本：`scripts/ui_callback_inventory.py`；输出：`host-a/ui_callback_inventory_20261227.txt`。

- 根窗口 `ReaderSliceWindow`：6 个 callback，**6/6** 已在 Rust 绑定。
- `ReaderUi`：74 个 callback，**74/74** 已在 Rust 绑定（覆盖 VS-01/VS-02 所需的翻页/切章/保存/返回/阅读设置/字体入口）。
- 所有 `export global`：226 个 callback，其中 1 个未被 Rust 绑定：`HomeUi.open_home_discover`。
  - 核对：`HomePage.slint` 的「去发现」/「去发现 ›」经页面局部 callback 在 `app.slint:420` 直接转发到 `ExploreUi.navigate-discover()`，`ExploreUi.navigate-discover` 本身已由 Rust 绑定；`HomeUi.open_home_discover` 是未使用的全局声明，**当前不是用户可见断链**，登记为低优先级清理项。

### 4.2 门禁基线（2026-12-27 本机实跑）

日志：`host-a/gates_20261227.log`。

| 检查 | 结果 |
|---|---|
| `python3 tools/ui_gate.py` | `app.slint=741 行；errors=0 warnings=0`，exit 0 |
| `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop', 'apps/xy-doctor'] errors=0 warnings=0`，exit 0 |

## 5. 本轮范围与限制

- 本轮先完成 **VS-01 阅读续读** 与 **VS-02 基础阅读设置** 的校准，以及对应 UI 增量（阅读入口、翻页/切章/保存/恢复、阅读设置/Binder/存储/主题/字体入口）。
- 其余 VS-03～VS-21 及 UI 其余模块在矩阵中标记 `待排查`，不在本检查点下结论。
- 真实桌面壳运行、全量根 workspace 测试、Android/私有语料由另一台主机（`host-b`）执行；当前主机只补单测/静态证据与汇总。
- 未修改业务代码、UI、schema；仅新增排查证据与只读脚本。