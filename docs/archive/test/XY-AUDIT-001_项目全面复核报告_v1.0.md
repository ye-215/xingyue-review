# XY-AUDIT-001：星阅项目全面复核报告 v1.0

| 项目 | 内容 |
|---|---|
| 日期 | 2026-12-23 |
| 基线 | `main` @ `9a4782c`（含 MD3 规范/原型首版）；Alpha.3 `0.1.0-alpha.3` |
| 范围 | 文档一致性、设计与原型、Android 代码/用户可见文案、测试与发布物、目录与流程 |
| 结论 | 代码基线可继续推进；**主要问题是文档/计划滞后、任务编号与流程重复、在线书源闭环尚未接通**。本轮已修文档与原型一致性问题，代码改动进入 `XY-PLAN-005` |

## 1. 已执行的复核

| 检查 | 方法 | 结果 |
|---|---|---|
| 根工作区测试 | `cargo test --workspace --quiet` | **131 passed / 0 failed** |
| Android 壳主机测试 | `cargo test --lib --quiet`（`apps/android`） | **14 passed / 0 failed** |
| 原型静态/运行检查 | `shot.py` + 交互脚本（书源筛选、详情三 Tab、阅读 chrome 显隐） | 语法/标签/控制台 0 报错；6 筛选项、3 Tab、默认隐藏 chrome 均通过 |
| 发布物核对 | `dist/` `.info.txt` / `.sha256` | Alpha.3：21,833,114 字节 / 20.82 MiB；sha256 `97d4aa97…`；versionName `0.1.0-alpha.3` |
| Git 状态 | `git status` / `git log` | 审计开始前无未提交改动；工作区干净 |
| 文档一致性 | README/索引/OVERVIEW/PLAN-004/ANDROID README/RUNBOOK/TEST-001 对照代码 | 发现多处时间点与数量过期，已在本轮整改或归档 |

## 2. 问题清单

### P0 — 立即整改（已在本轮文档整治中处理）

| # | 问题 | 证据 | 处置 |
|---|---|---|---|
| P0-1 | 总索引 v1.43 / README / OVERVIEW 仍写 T22 🟡、Alpha.2、Android 11 测试、旧五页签五页；实际为 T22.1/Alpha.3、Android 14 测试、书源管理二级页已交付 | 旧 `README.md` 开头、`00-项目文档总索引.md` §0、`XY-OVERVIEW-001 v1.3` | 本轮重写 README、索引 v2.0、OVERVIEW v1.4；旧索引/旧版本归档 |
| P0-2 | `XY-PLAN-004 v1.5` 只有 T23–T28 旧 UI 任务，未排入**在线书源闭环**（搜索→详情→目录→正文→阅读）、书源管理 v2、订阅/统计/备份落地，且仍以 v0.7 壳为准 | `XY-PLAN-004` §7；`PHASE1B-T22-DEVICE-CHECKLIST.md` 说明在线闭环未接入 | 新建 `XY-PLAN-005 v1.0`（T23–T38，B0–B5）；PLAN-003/004 归档 |
| P0-3 | `apps/android/README.md` 表仍写「设置」旧顺序、测试 10 个、Alpha.1 当前；与 Alpha.3 实际界面和 14 测试不符 | `apps/android/README.md` §1/§5 | 重写为 Alpha.3 实况，补书源管理与 14 测试 |

### P1 — 影响主线/体验（排入计划，未在本轮改代码）

| # | 问题 | 证据 | 计划处置 |
|---|---|---|---|
| P1-1 | 在线书源闭环未实现：Android 搜索仅显示结果列表，不能进详情/目录/正文并加入书架阅读 | `app_core.rs` 仅 `perform_search`；清单说明 | T25 服务层 + T26 后界面接入 |
| P1-2 | 用户界面泄漏内部任务编号/开发文案：如「T27 迁移到二级页」「T24 接入…」「T25 接入…」「T26 接入…」 | `apps/android/ui/app.slint` 多处 | T26 清理全部用户可见任务号/Phase 文案；之后代码评审拦截 |
| P1-3 | 书源管理缺详情、逐阶段测试、本地/网络/二维码导入、排序/批量/清理；当前仅粘贴导入/启停/删除/导出 | `app_core.rs`、`app.slint` | T31 书源管理 v2 |
| P1-4 | 引擎侧 23 条失败未收敛；50 源 PASS 仅 36% | `XY-TEST-002` §3–§4 | T24 第一批、T36 200 源回归（G2 口径） |
| P1-5 | 订阅/阅读统计仍是占位；SPEC-001 尚无 RSS/统计表 | `app.slint` 占位；`XY-SPEC-001 v0.6` | T23 补表草案；T32–T34 落地 |
| P1-6 | 阅读页现有 UI 与 MD3 规范差距大：标题/控制条常显、只有三主题按钮、无目录/书签/书内搜索/阅读设置面板 | `app.slint` 阅读区 | T29 阅读 chrome 与设置 |
| P1-7 | 测试计划/RUNBOOK 仍写 L2=10、L1=129/131 混用、APK 20.82MiB 对应 Alpha.1 | `XY-TEST-001 v0.2`、`RUNBOOK v0.1` | 本轮升 v0.3 / v0.2 更正 |

### P2 — 文档与流程（本轮已处理）

| # | 问题 | 处置 |
|---|---|---|
| P2-1 | 活动目录堆叠旧版本：COMPAT v0.2/v0.3、PLAN-001–004、旧原型 `ui-prototype.html`、旧 RUNBOOK/TEST | 移入 `docs/archive/`；归档 README 登记替代关系 |
| P2-2 | `00-项目文档总索引.md` 88KB、把状态/任务表/评审/变更全部堆在入口 | 精简为 v2.0 入口（现状快照 + 文档地图 + 维护规则）；旧版全文归档 |
| P2-3 | 文档多处重复维护同一任务状态，容易漂移 | `XY-PLAN-005` §6：本计划为唯一任务源；索引只放快照 |
| P2-4 | 原型与规范 3 处不一致：书源筛选 4 vs 6；书源详情 Tab 不可点；阅读默认显示 chrome | 本轮已修原型并同步 DESIGN-003 v0.2；交互脚本复验通过 |
| P2-5 | 空目录 `.gitkeep` 与活动文档混放 | 清理已有文档目录的 `.gitkeep`（保留 `spike-reports/.gitkeep` 等仍有空目录用途的除外） |
| P2-6 | 旧 `XY-DESIGN-002 v0.2` 与 `XY-DESIGN-003` 并行，入口未标明哪份生效 | 在索引/README 标明：002 是现行实现基线，003 待确认后替代；T23 归档 002 |
| P2-7 | 用户可见列表页文案仍有 T24/T25/T27 等编号（与 P1-2 同源） | 列入 T26 必改项，并在 T23 验收清单加“无内部编号”检查 |

## 3. 已验证的积极结论

- 核心 11 个 crate 测试稳定：131 通过，无 ignored 失败；Android 壳 14 测试通过。
- Alpha.3 的包体、sha256、versionName 与清单自洽；书源启停/删除/导出、末页 100%、overlay 返回均有主机测试（`source_management_toggle_delete_and_export`、`reading_to_last_page_reaches_full_progress`、`ui_context_source_manager_toggle_delete_and_overlay_back`）。
- MD3 规范与原型已统一为 **5 主页面 + 16 二级页 = 21 个全屏界面 + 13 类浮层**；原型 6 项筛选、详情三 Tab、默认隐藏 chrome 可交互。
- `dist/` 历史版本完整（alpha.1/alpha.2/alpha.3 + T19），未发现交付物缺失。

## 4. 复核后立即执行顺序

1. K40 按 `apps/android/PHASE1B-T22-DEVICE-CHECKLIST.md` 验收 Alpha.3（B0）。
2. 用户确认 `XY-DESIGN-003 v0.2` §9 的 6 项推荐默认（B0）。
3. 启动 T23 设计与需求基线冻结，然后 T24→T25 打通在线书源闭环（B1）。
4. 每个里程碑 1 个 APK + 1 份清单；任务状态只回填 `XY-PLAN-005` §4，索引只更新快照行。

## 5. 变更记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-23 | v1.0 | 初版：复核测试/文档/原型/发布物；列 P0/P1/P2 问题与处置；确认 131/14 基线与 Alpha.3 产物 |
