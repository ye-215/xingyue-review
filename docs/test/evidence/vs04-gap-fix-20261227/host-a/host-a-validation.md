# VS-04 找书加书架缺口 GAP-008～011 修复：主机 A 实现与轻量验证记录

- 日期：2026-12-27
- 分支：`task/vs04-gap-fix-a`（基于 `origin/main aaf3680`，含 `XY-PLAN-019` 规划提交）
- 环境：2 vCPU / 3.9 GiB RAM / 无 swap；`CARGO_TARGET_DIR=/home/user/.cache/xy-m5-target`；全部 `--offline -j 1` 串行执行。
- 范围：按 `XY-PLAN-019` 修复 GAP-008、GAP-009、GAP-010、GAP-011 与 OBS-008；遵守 `XY-ARCH-005/007/008/009/011`、`XY-SPEC-003 v1.5 §2.13`、`XY-ENG-001/002`、`XY-DESIGN-004/005/006`、`XY-PLAN-016` 与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`；未改 schema/迁移/依赖/`BookDetailPage.slint`/README 与全局规范文档。

## 1. 实现内容

- **GAP-008（P1 非法分组半写入）**
  - `crates/xy-reader-app/src/library/usecases/add_book_to_shelf.rs`（127 行）：在 `find_by_source_url` 等任何读写前，对分组名做 trim/空值归一化并调用 `validate_book_group_name`；非法分组直接返回 `InvalidInput`，书籍、目录、分组零写入；合法分组继续使用归一化后的名称完成组合写入。
- **GAP-009（详情加载消息残留）**
  - 新增 `apps/reader-desktop/src/bindings/detail_message.rs`（104 行，含 3 项单测）：纯函数 `detail_message_for` 统一投影详情消息条；优先级为动作结果 > 详情加载失败 > 加载/更新中保留当前提示 > `Ready + Idle` 清空「正在加载详情…」。
  - `apps/reader-desktop/src/bindings/book_detail.rs`（344 行）：`apply_detail_state` 改为统一调用消息投影，不再由多个分支各自覆盖/漏清；`detail_failed` 与 `detail_error_text` 语义保持。
- **GAP-010 + OBS-008（空关键词与错误态占位）**
  - `apps/reader-desktop/src/bindings/search.rs`（294 行）：新增 `normalize_search_query` 与 `search_state_code`；`execute_search` 对空/纯空格输入递增 `generations.search`、清理详情与结果、重置 `host.search` 为 Idle、提示「请输入搜索关键词」、状态置 `prompt`，不调用 `prepare_search`/不创建后台任务；非空输入使用 trim 后关键词继续搜索；`apply_search_state`/打开搜索页同步投影状态码。
  - `apps/reader-desktop/ui/page_ui.slint`：`SearchUi` 新增 `search-state: "idle"`；`apps/reader-desktop/ui/app.slint`（742 行）向 `SearchPage` 传 `state: SearchUi.search-state`。
  - `apps/reader-desktop/ui/pages/SearchPage.slint`（152 行）：新增 `state` 入参；重试按钮仅在 `error/partial/empty` 显示；错误态隐藏空结果占位；空占位标题按 `prompt/idle`、`loading`、`empty` 区分；仅复用现有 `Theme.*` token，无新增颜色/字号字面量。
  - 发现页空搜索：`apps/reader-desktop/ui/explore_ui.slint` 新增 `discover-search-error`；经 `routes/DiscoverRoute.slint`、`pages/DiscoverPage.slint`（260 行）透传到 `components/DiscoverPanels.slint`（654 行）`DiscoverSourcesPanel`，在搜索框下方用 `Theme.danger` 显示就地提示；`bindings/explore.rs`（779 行）空词写「请输入搜索关键词」并停留当前页，非空成功清空提示，`open_discover_view` 打开时重置。
- **GAP-011（动作级安全中文错误文案）**
  - 新增 `crates/xy-reader-app/src/shared/error_text.rs`（161 行，含 4 项单测）：`safe_error_text` 仅对 `SourceFailed` 复用 `SourceFailure::user_message()`；`BookNotFound` 映射固定中文；`InvalidInput`/`ContentUnavailable` 仅在短中文、无控制符、无协议 URL 时保留；其余技术错误回落调用方动作级中文兜底，并将原始技术错误写入 stderr 日志；不改全局 `ReadingError::user_message()`/`SourceFailure::user_message()`。
  - `crates/xy-reader-app/src/features/search/mod.rs`（223 行）、`features/book_detail/mod.rs`（180 行）、`features/explore/feature.rs`（478 行，保持棘轮基线）接入安全映射；新增 `features/explore/error_text.rs`（5 行）短入口以控制 `feature.rs` 行数，未改 `features/explore/state.rs` 或 GAP-012 清错逻辑。
  - `apps/reader-desktop/src/bindings/explore.rs`（779 行）保存发现源/置顶失败与 `book_detail.rs` 打开阅读失败使用动作级安全中文兜底；从 `explore.rs` 抽取原 `status_code`/`category_message` 到新增 `apps/reader-desktop/src/bindings/explore_projection.rs`（57 行，含 1 项单测）以腾出 795 行棘轮余量。
- **测试**
  - 新增 `crates/xy-reader-app/tests/vs04_gap_fixes.rs`（98 行，3 项）：GAP-008 非法保留名/超长分组零写入 + 合法分组 trim 写入；GAP-009/GAP-011 `BookNotFound` 安全中文与未加载详情前置提示；OBS-008 `ExploreFeature::open_search` trim/空词判定。
  - `features/search/mod.rs` 新增 `technical_and_chinese_errors_use_safe_action_messages`；`shared/error_text.rs` 4 项单测。
- **范围说明**
  - `open_reading_async` 回调的 `Result<(), String>` 来自 ReaderFeature 字符串错误；本轮不扩大改造 ReaderFeature，故详情动作失败统一显示固定安全中文「打开阅读失败，请稍后重试」，不把底层英文/存储细节带进消息条。
  - GAP-012（坏源切好源旧错误残留）保持移交 VS-16，本轮未修改 `ExploreFeature::select_source`/`load_categories_for` 清错逻辑；暂停项 `OBS-003`/`OBS-004②`/`GAP-004` 与 `OBS-005/006/007` 未触碰。

## 2. 文件行数核对

| 文件 | 行数 | 约束/结果 |
|---|---|---|
| `crates/xy-reader-app/src/features/explore/feature.rs` | 478 | 保持 478 棘轮基线 |
| `apps/reader-desktop/src/bindings/explore.rs` | 779 | 低于 795 棘轮基线 |
| `apps/reader-desktop/ui/app.slint` | 742 | 低于 760 上限 |
| `crates/xy-reader-app/src/shared/error_text.rs`（新） | 161 | ≤400 |
| `crates/xy-reader-app/src/features/explore/error_text.rs`（新） | 5 | ≤400 |
| `crates/xy-reader-app/tests/vs04_gap_fixes.rs`（新） | 98 | ≤400 |
| `apps/reader-desktop/src/bindings/detail_message.rs`（新） | 104 | ≤400 |
| `apps/reader-desktop/src/bindings/explore_projection.rs`（新） | 57 | ≤400 |
| `apps/reader-desktop/src/bindings/book_detail.rs` | 344 | ≤400 |
| `apps/reader-desktop/src/bindings/search.rs` | 294 | ≤400 |
| `apps/reader-desktop/ui/pages/SearchPage.slint` | 152 | 未改页面结构与 token |
| `apps/reader-desktop/ui/pages/DiscoverPage.slint` | 260 | 仅新增属性透传 |
| `apps/reader-desktop/ui/components/DiscoverPanels.slint` | 654 | 仅新增搜索提示文本 |

未修改 `crates/xy-reader-store`、迁移文件、`Cargo.toml`/`Cargo.lock`、`apps/reader-desktop/ui/pages/BookDetailPage.slint`、架构/UI 规范文档与审计文档。

## 3. 本机实际运行结果

| 检查 | 命令 | 结果 | 日志 |
|---|---|---|---|
| VS-04 缺口集成测试 | `cargo test -p xy-reader-app --test vs04_gap_fixes --offline -j 1` | **3 passed / 0 failed / 0 ignored**；exit 0 | `host-a-cargo-test-vs04-gap-fixes.txt` |
| 应用层库单测 | `cargo test -p xy-reader-app --lib --offline -j 1` | **30 passed / 0 failed / 0 ignored**；exit 0 | `host-a-cargo-test-lib.txt` |
| 现有回归 | `cargo test -p xy-reader-app --test b_find_and_add_book --test u_p3_real_source_host --test o_explore --offline -j 1` | `b_find_and_add_book` **1/0**；`o_explore` **6/0**；`u_p3_real_source_host` **2/0**；exit 0 | `host-a-cargo-test-regression.txt` |
| 根 fmt | `cargo fmt --all -- --check` | exit 0 | `host-a-format-and-gates.txt` |
| 桌面壳 fmt | `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml -- --check` | exit 0 | `host-a-format-and-gates.txt` |
| UI 门禁 | `python3 tools/ui_gate.py` | `app.slint=742 行；errors=0 warnings=0`；exit 0 | `host-a-format-and-gates.txt` |
| 引擎门禁 | `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']`，`errors=0 warnings=0`；exit 0 | `host-a-format-and-gates.txt` |
| 桌面壳类型检查（不链接） | `cargo check --tests --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1` | exit 0；`Finished dev profile ... 2m 01s`；仅既有 `ReaderPage.slint` 未使用组件告警 | `host-a-cargo-check-desktop-tests.txt` |
| 差异卫生 | `git diff --check` | exit 0 | 本报告所在提交 |

补充：`vs04_gap_fixes`/回归测试出现的 `tests/support/mod.rs` dead_code 告警来自共用夹具既有未用方法，不影响测试通过；未新增依赖。

## 4. 主机 A 未执行项（交主机 B）

- 桌面壳链接/运行 `cargo test --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1` 与桌面壳 `cargo build`（主机 A 2 vCPU/3.9 GiB 无 swap，按方案不跑链接/全量）；
- 根 workspace `cargo test --workspace --no-fail-fast --offline -j 1` 与既有 root 权限失败项的 `nobody` 同二进制复验；
- `xy-doctor` 冒烟、Xvfb+openbox 真实 UI（1280×800 / 720×520）复验 GAP-008/009/010/011 + OBS-008、截图与数据库快照，按 `XY-PLAN-019 §5.4` 执行；
- 环境受限未执行项（不冒充通过）：Android NDK 检查、fixture 200 源缺少 `corpus/private/unique.json`、无托管 GitHub Actions 实跑。

结论：主机 A 实现与轻量验证完成（全部 exit 0），待主机 B 全量/真实 UI 复核；不得在主机 B 回传前宣称最终验收通过。

## 5. 主机 B 复核问题 N1～N3 修复与主机 A 验证（2026-12-27，追加）

- 依据：`docs/plan/XY-PLAN-020_VS04复核问题N1至N3修复方案_v1.0.md`、`remote-b.md §4`；遵守架构/UI/最新整合原型约束，不改 schema/依赖/`app.slint`/`BookDetailPage.slint`/GAP-012/暂停项。
- **N1（P2 搜索错误态布局回归）**：`apps/reader-desktop/ui/pages/SearchPage.slint`（158 行）在消息横幅后增加 `results.length == 0 && state == "error"` 的透明 `vertical-stretch: 1` 占位，恢复错误横幅/重试紧跟搜索说明区域，同时保持错误态不显示空结果占位与示例源说明（OBS-008 不回退）。
- **N3（P3 空白关键词输入框未清空）**：`apps/reader-desktop/src/bindings/search.rs`（296 行）空词分支在清结果/设提示/置 `prompt` 时补充 `window.set_search_query("".into())`（带 GAP-010/N3 注释），保持不发起搜索、代次递增、旧详情/结果/keys 清理与提示文案；非空分支 trim 后检索不变。
- **N2（P3 宽屏发现页空源态提示后 chips 下坠）**：`apps/reader-desktop/ui/components/DiscoverPanels.slint`（663 行）给 `search-error` 提示 `Text` 与分组 `FlexboxLayout` 显式 `vertical-stretch: 0`，并在空源态（`entries.length == 0`）的空态提示前增加透明 `vertical-stretch: 1` 占位，使宽屏空源态提示与 chips 紧凑位于搜索框下方、空态主体仍居下；有书源 `ScrollView` 与窄屏结构不变，提示文案/token 不变。
- **主机 A 复跑结果（全部 `--offline -j 1`，exit 0）**：
  - 根 fmt / 桌面壳 fmt / `ui_gate`（`app.slint=742；errors=0 warnings=0`）/ `engine_gate`（v1.6 members=15 11/11 两壳，0/0）通过，日志 `n1n3n2-format-and-gates.txt`；
  - `cargo check --tests --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1` exit 0（仅既有 `ReaderPage.slint` 未使用组件告警，Slint 编译通过，确认 `FlexboxLayout`/`Text` 拉伸属性生效），日志 `n1n3n2-cargo-check-desktop-tests.txt`；
  - `vs04_gap_fixes` **3 passed / 0 failed**，app lib **30 passed / 0 failed**，回归 `b_find_and_add_book` 1/0、`o_explore` 6/0、`u_p3_real_source_host` 2/0，日志 `n1n3n2-cargo-test-vs04-gap-fixes.txt`、`n1n3n2-cargo-test-lib.txt`、`n1n3n2-cargo-test-regression.txt`。
- 主机 A 未执行（交主机 B 二轮复核）：桌面壳 build/test、根 workspace 全量（root 既有权限 1 项 `nobody` 同二进制复验）、Xvfb 真实 UI 宽 1280×800/窄 720×520 验证 N1/N2/N3、截图与受限项登记；主机 B 需基于含本修复提交的 `origin/task/vs04-gap-fix-a` 复核，证据新增 `remote-b-n1n3n2*` 不覆盖旧 `remote-b*`。
- 结论：N1/N3/N2 主机 A 实现与轻量验证完成（全部 exit 0），待主机 B 受影响项复跑与真实 UI 确认后关闭；VS-04 仍暂不判 A。
