# VS-04 复核问题 N1～N3 修复 主机 B 复核报告（remote-b-n1n3n2）

- 日期：2026-12-27
- 复核人：主机 B（remote-b）
- 待复核实现：主机 A 分支 `origin/task/vs04-gap-fix-a` @ `94c810f`（`fix(vs04): 修复复核问题N1至N3并记录主机A验证`；父提交 `f72a336` 文档、`b269e10` GAP-008～011 修复）
- 复核分支：`task/vs04-gap-fix-b-r2`（基于 `94c810f` 新建，只读复核，仅新增本目录 `remote-b-n1n3n2*` 证据，未改业务代码/UI/测试/schema/依赖）
- 前置阅读：XY-PLAN-020（N1～N3 修复方案）、`remote-b.md` §4（上一轮 N1～N3 缺陷描述）、XY-PLAN-019、XY-ARCH-005/007/008/011、XY-DESIGN-004/005/006、XY-PLAN-016、整合原型 `ui-prototype-paper-ink-integrated-v1.html`（搜索页/发现页片段）
- 代码审阅：`git diff b269e10..94c810f` 仅涉及 `apps/reader-desktop/src/bindings/search.rs`、`apps/reader-desktop/src/bindings/explore.rs`、`apps/reader-desktop/ui/pages/SearchPage.slint`、`apps/reader-desktop/ui/components/DiscoverPanels.slint`、`crates/xy-reader-app/src/features/search/mod.rs`、`docs/**`；未触碰 `BookDetailPage.slint`、store/迁移、`Cargo.toml/lock`、`features/explore/state.rs`，GAP-012（移交 VS-16）逻辑未改动。

## 1. 环境与自动化结果

环境：5 vCPU / 8.2 GiB / 无 swap；rustc/cargo 离线；`CARGO_TARGET_DIR` 复用上一轮缓存。详见 `remote-b-n1n3n2-environment.txt`。所有 cargo 命令带 `--offline -j 1` 串行执行。

| 项目 | 结果 | 日志 |
|---|---|---|
| 桌面壳 build | EXIT=0 | `remote-b-n1n3n2-desktop-build.txt` |
| 桌面壳 cargo test | **34 passed / 0 failed / 2 ignored**，EXIT=0 | `remote-b-n1n3n2-desktop-test.txt` |
| 根 workspace 全量（--no-fail-fast） | **418 passed / 1 failed / 0 ignored**，EXIT=101；唯一失败为既有 root 权限项 `e_basic_maintenance::restore_succeeds_with_warning_when_cache_clear_fails` | `remote-b-n1n3n2-workspace-test.txt` |
| nobody 复验同一二进制 | **7 passed / 0 failed**，EXIT=0 → 全量有效口径 **419 passed / 0 failed** | `remote-b-n1n3n2-workspace-nonroot.txt` |
| `vs04_gap_fixes` | **3 passed / 0 failed**，EXIT=0 | `remote-b-n1n3n2-vs04-gap-fixes.txt` |
| `xy-reader-app --lib` | **30 passed / 0 failed**，EXIT=0 | `remote-b-n1n3n2-app-lib.txt` |
| 根 cargo fmt --all -- --check | EXIT=0 | `remote-b-n1n3n2-fmt-gates.txt` |
| 桌面壳 cargo fmt -- --check | EXIT=0 | 同上 |
| `ui_gate.py` | app.slint=742 行；errors=0 warnings=0，EXIT=0 | 同上 |
| `engine_gate.py` | v1.6 members=15 target_crates=11/11；errors=0 warnings=0，EXIT=0 | 同上 |

行数与结构核对：`SearchPage.slint` 158、`bindings/search.rs` 296、`DiscoverPanels.slint` 663、`app.slint` 742（≤795）、`explore.rs` 779（≤795）、`explore/feature.rs` 478（未增长）、`bookshelf.rs` 1129；schema 仍 v11（`LATEST_SCHEMA_VERSION=11`，迁移至 `0011_normalize_book_groups.sql`）。`git diff --check b269e10..94c810f` 仅有 3 处主机 A 证据日志「文件末尾多余空行」提示（不影响门禁，fmt/gates 全绿）。

## 2. 真实 UI 复核（Xvfb :99 + openbox + xdotool，宽 1280×800 / 窄 720×520）

数据目录独立临时 `XINGYUE_DESKTOP_DATA_DIR=/tmp/vs04-n1n3n2-data`，初始为空书架（仅内置「星阅示例书」3 章）。书源夹具：`remote-b-n1n3n2-fixture-explore.json`（星阅示例源 + VS04坏发现源）、`remote-b-n1n3n2-fixture-online.json`（VS04在线测试源，`https://vs04-online.test` 必失败）、`remote-b-n1n3n2-fixture-local.json`（本地回环夹具源 `http://127.0.0.1:18089`，Python 内置 http.server 提供 Search/BookInfo/Toc/Content 页面，1.8s 延迟用于捕捉 loading/partial 态；不访问外网）。截图共 22 张（编号沿用操作顺序，有跳号），见 `remote-b-n1n3n2-screenshots/`。

### N1：错误横幅不再贴页面底部 — **通过**

- 宽屏 partial 态：星阅示例源 + 坏发现源 + 本地回环源启用，搜索「剑来」→ loading 态（16）后进入 partial：本地回环命中 1 条、坏源失败，错误横幅与「重试」按钮紧贴搜索说明文字下方（12、17），不贴底部；「换个关键词再试试」空结果占位与示例源说明均不显示。
- 宽屏全失败态：仅启用 VS04在线测试源（其余停用，57），搜索「剑来」→ 横幅「全部源失败：VS04在线测试源：网络连接失败」+「重试」紧跟搜索说明区（56），页面底部无任何遗留占位；右侧「从左侧搜索结果选择一本书」详情占位正常。
- 窄屏 720×520 全失败态：同配置搜索 → 横幅与「重试」位于搜索说明正下方（54），不贴页面底部（修复前消息条被推到窗口底缘）。
- 回归：正常空结果（关键词无命中）仍显示「换个关键词再试试」占位与重试（上一轮 26 号同场景验证；本轮 25/26/29 号为 Ready 态与详情回归）；loading/prompt 态位置正常（16、20）。

### N3：搜索输入归一化 — **通过**

- 纯空格回车（宽屏，Ready 态）：输入框立即清空为占位符、提示「请输入搜索关键词」、旧结果与右侧详情清空、无「找到 N 条结果」、无重试按钮（20）；仅启用本地回环源时重复验证一致（27）。
- trim 写回：输入「␣␣剑来␣␣」回车 → 加载态输入框已写回「剑来」（21），加载完成后正常检索 1 条结果、消息条与重试正常（22）。
- 窄屏：全失败错误态下输入纯空格回车 → 输入框清空、「请输入搜索关键词」、旧「全部源失败」横幅与重试消失（55）。

### N2：发现页空源态提示布局 — **通过**

- 宽屏无书源空态（`entries` 为空）：空回车 →「请输入搜索关键词」紧贴搜索框下方，「全部」分组 chips 紧跟提示之下，下方为空态插画与「管理书源」按钮，无大段空白（03）；对比修复前（上一轮 `remote-b-screenshots/03_discover_empty_enter_hint.png` chips 被推至面板中部）布局已收敛。无提示空态不回退（02）。
- 宽屏有书源提示态：导入 3 个源后空回车，提示/chips/源列表紧凑无错位（10、11），与上一轮 40 号一致。
- 窄屏 720×520 无书源空态：提示、chips、空态位置正常（05）。

### GAP-008 / 009 / 010 / 011 + OBS-008 快速回归 — **通过**

- GAP-009：宽屏点击本地回环源结果打开详情，加载完成无「正在加载详情…」残留（18、26、30）。
- GAP-008/011：详情页分组输入「全部」点「加入书架」→ 提示「操作失败：「全部」「默认」为内置分组名，不能使用」，纯中文无 `invalid input:` 前缀（43）；前后 DB 快照逐字节一致（`remote-b-n1n3n2-db-before-gap-regression.txt` vs `-db-after-gap-regression.txt`），books/chapters/book_groups/book_group_members 零新增。
- GAP-010：发现页空回车提示并停留（03、05）；搜索页空词/纯空格提示并清空（20、27、55）。
- OBS-008：真实路径失败态不与「换个关键词再试试」空占位并存（12、54、56）。

### DB 快照

- 导入 3 源后：`remote-b-n1n3n2-db-after-import.txt`（4 源含本地回环）。
- GAP 回归前后：`remote-b-n1n3n2-db-before-gap-regression.txt` / `-db-after-gap-regression.txt`（diff 为空）。
- 最终：`remote-b-n1n3n2-db-final.txt`（schema_max=11；books 仅内置星阅示例书 3 章；最终书源状态为仅 VS04在线测试源启用，其余 3 源停用——为 N1 全失败场景人为切换所致，如实记录）。

## 3. 结论

- N1、N2、N3 修复均经宽/窄屏真实 UI 与自动化确认生效，无回归；GAP-008/009/010/011 + OBS-008 快速回归通过；GAP-012（移交 VS-16）与暂停项未被触碰。
- 自动化全绿（桌面壳 34/0、有效全量 419/0、vs04_gap_fixes 3/0、app lib 30/0、fmt/ui_gate/engine_gate 全 0 错误 0 警告）。
- 建议：N1～N3 修复可合入 `task/vs04-gap-fix-a`；VS-04 可判定为 A（GAP-012 按 VS-16 计划跟踪）。

## 4. 受限项（如实登记）

- 无 Android NDK/`aarch64-linux-android` 目标（离线 `cargo check` 不可用，与历轮一致）。
- 无 `corpus/private/unique.json`（`engine_fixture.py --check` EXIT=2）。
- 无托管 CI（本地 Gitee 仓库）；无真实外网书源（全部使用 `fixture://` / `.test` / 本地回环夹具）。
- 详情加载失败+重试 UI 态离线不可自然触发，由 `vs04_gap_fixes` 单测与代码审阅覆盖。
- 根 workspace 全量唯一失败为既有 root 权限项，已用 nobody 以同一二进制复验 7/7 通过。

## 5. 证据索引

- 日志：`remote-b-n1n3n2-environment.txt`、`-desktop-build.txt`、`-desktop-test.txt`、`-workspace-test.txt`、`-workspace-nonroot.txt`、`-vs04-gap-fixes.txt`、`-app-lib.txt`、`-fmt-gates.txt`、`-app-log.txt`
- DB：`-db-after-import.txt`、`-db-before-gap-regression.txt`、`-db-after-gap-regression.txt`、`-db-final.txt`
- 夹具：`-fixture-explore.json`、`-fixture-online.json`、`-fixture-local.json`（mock 服务脚本为进程文件，未入库）
- 截图：`remote-b-n1n3n2-screenshots/`（22 张，编号有跳号，正文按编号引用）
