# XY-PLAN-020：VS-04 复核问题 N1～N3 修复方案 v1.0

| 字段 | 内容 |
|---|---|
| 文档编号 | XY-PLAN-020 |
| 版本 | v1.0 |
| 日期 | 2026-12-27 |
| 状态 | **已完成·主机 B 二轮复核通过并合入 `main`，VS-04 判定为 A（`XY-IMPL-060`）**；主机 A 修复提交 `94c810f`（方案 `f72a336`），主机 B 首轮 `bf26521` 复核发现 N1～N3，主机 B 二轮 `task/vs04-gap-fix-b-r2 @ bfcecfd` 复核 N1/N2/N3 全部通过；GAP-008～011 + OBS-008 不重开并已关闭 |
| 代码基线 | 基线 `main aaf3680`；主机 A `task/vs04-gap-fix-a @ 94c810f`；主机 B 二轮 `task/vs04-gap-fix-b-r2 @ bfcecfd`；集成合并 `b4d840a`、`f6de6f0` 并推送 `main` |
| 直接依据 | `XY-PLAN-019`、`docs/test/evidence/vs04-gap-fix-20261227/remote-b.md`（§4 N1～N3）、`remote-b-n1n3n2.md`（二轮复核报告）、主机 B 截图（首轮 02/03/25/28/32/38/40；二轮 02/03/05/10/11/12/17/20/21/22/27/54/55/56）、`XY-PLAN-017`、`XY-IMPL-004`、`XY-IMPL-060`、最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` |
| 主题范围 | VS-04 找书加书架复核新增的 3 项问题：**N1（P2，搜索错误态布局回归）**、**N3（P3，空白关键词提示后输入框未清空）**、**N2（P3，宽屏发现页空源态提示后分组 chips 下坠）**；三项一起修复并重新由主机 B 复核 |
| 不纳入 | `GAP-012` 已移交 VS-16；`OBS-003`/`OBS-004②`/`GAP-004` 暂停；`OBS-005`/`OBS-006`/`OBS-007` 不顺手改；不重做页面视觉、不新增业务功能 |

---

## 1. 目标、范围与停止线

### 1.1 目标

在不改 schema、依赖、业务语义、页面视觉结构和既有主链路的前提下，关闭主机 B 在 `task/vs04-gap-fix-b @ bf26521` 复核发现的三项问题：

1. **N1（P2，UI 布局回归）**：搜索页处于 `state == "error"` 且无结果时，保留竖向弹性占位，使错误横幅与「重试」紧跟在搜索说明区域之后，不再被推到页面底部；错误态仍不显示「换个关键词再试试」空结果占位与示例源说明（维持 OBS-008 修复效果），宽屏 1280×800 与窄屏 720×520 一致。
2. **N3（P3，细节偏差）**：搜索页输入纯空格并回车/点击搜索后，行为保持为提示「请输入搜索关键词」、不发起搜索、取消在途代次并清空旧结果/旧详情，同时将输入框归一化为空串（`query=""`），符合 `XY-PLAN-019 §3.3`「空词时归一化为空串/提示」。
3. **N2（P3，UI 布局观察）**：宽屏发现页空源态（尚未导入任何书源、`entries.length == 0`）在搜索框空回车显示提示后，提示位于搜索框紧下方，分组 chips 与空态提示不因新增提示行而下坠/产生大段空白；有书源态与窄屏布局保持正常，`XY-PLAN-019` 已加的 `discover-search-error` 提示仍可见。

### 1.2 不做与停止线

- 不改数据库 schema（保持 v11，无 `0012+`）、迁移、`Cargo.toml`/`Cargo.lock` 依赖版本、业务用例/Feature/Host 状态机。
- 不改已由主机 B 复核生效的 GAP-008/009/010/011 + OBS-008 实现（仅在 N3 空词分支补清输入框、在 N1 错误态恢复弹性占位），不重开旧问题。
- 不改 `SearchPage.slint` 的纸墨视觉结构、不改 `DiscoverPanels.slint` 的双栏/窄屏页面结构；不新增颜色/字号/间距字面量，全部沿用 `Theme.*` 现有 token；不改 `BookDetailPage.slint`、书架/阅读/订阅/设置/书源管理页面。
- 不触碰 `GAP-012`（移交 VS-16）、`OBS-005`（随 GAP-004 暂停）、`OBS-006`/`OBS-007`；不新增 `ExploreUi`/`SearchUi` 之外的状态属性；不把业务校验搬进 `.slint`。
- 不改 `apps/reader-desktop/ui/app.slint`（当前 742 行，≤760 上限）；新文件 ≤400 行；迁移旧文件棘轮不净增长；所有 cargo 串行 `--offline -j 1`。
- 资源/耗时为排期估算，不是性能验收结论（`XY-ARCH-011 §6.1`）。

### 1.3 完成判定

- N1/N3/N2 代码、轻量测试/门禁、主机 A 证据、主机 B 受影响项复跑与真实 UI 截图全部通过，且主机 B 报告明确 N1/N2/N3 关闭。
- `XY-IMPL-060` 在整合阶段回填最终 A/B 结果与受限项；VS-04 是否判 A 仍以整片复核结论为准（GAP-012 已移交 VS-16 不阻塞）。
- schema v11；`ui_gate`/`engine_gate` 0/0；`app.slint=742`（≤760）；根 workspace 既有 root 权限 1 项继续以 `nobody` 同二进制复验并如实登记，不宣称 root 全绿。
- 文档状态同步：本方案、`XY-PLAN-019` 状态、`03_gap_register.md`、`06_vs04_audit.md`、`01/02/04`、`XY-PLAN-017`、`XY-OVERVIEW-001`、README、`00-项目文档总索引.md`。

---

## 2. 问题事实、根因与修复设计

### 2.1 N1（P2，搜索错误态布局回归）

**主机 B 复核事实（`remote-b.md §4`，截图 28/38）**
- 宽屏 1280×800 真实源搜索「测试」全失败（`state="error"`）时，错误横幅「全部源失败：VS04在线测试源：网络连接失败」+「重试」出现在页面左下角（y≈635），搜索框与说明后出现大段空白（`28_real_source_error_banner_no_placeholder.png`）；窄屏 720×520 同样下坠到页面底部（y≈483，`38_narrow_search_error_banner_bottom.png`）。
- GAP-010/OBS-008 修复已生效：错误态不再显示「换个关键词再试试」空占位与示例源说明，错误文案为中文安全文案。

**根因**
- `apps/reader-desktop/ui/pages/SearchPage.slint` 的根 `VerticalLayout` 在错误态隐藏了 `PaperPanel`（原承担 `vertical-stretch: 1`）后，没有其他 `vertical-stretch` 子项；Slint 竖向布局把剩余高度分配到消息横幅前/间，导致错误横幅与重试按钮被推到底部。`state` 属性已由 `SearchUi.search-state` 正确投影，纯布局问题，不涉及 Binder/Feature。

**修复设计（`SearchPage.slint`，仅在错误态补弹性占位）**
- 在消息横幅之后、结果/空态面板之前增加条件透明占位：
  - `if root.results.length == 0 && root.state == "error" : Rectangle { vertical-stretch: 1; background: transparent; }`
  - 仅 `ERROR` 无结果时占用剩余高度；错误横幅保持紧跟搜索说明区域，不显示空占位文案（OBS-008 修复不回退）。
- 不改 `state` 投影逻辑、不改 `SearchPage` 属性/回调、不改 `SearchUi`/`app.slint`；不新增 `Theme` token；预计 `SearchPage.slint` 152→约 158 行。

**验证**
- 主机 A：`ui_gate`/`engine_gate`、桌面壳 fmt、`cargo check --tests`；静态核对 `SearchPage` 条件分支与预览/截图路径。
- 主机 B：真实 UI 宽 1280×800 + 窄 720×520 触发全失败错误态，确认横幅/重试在搜索说明下方（不贴底）、无空结果占位/示例源说明；`partial`（有结果+错误摘要）与 `empty`/`loading`/`prompt` 状态回归正常。

### 2.2 N3（P3，空白关键词输入框未归一化为空串）

**主机 B 复核事实（`remote-b.md §4`，截图 25）**
- 搜索页输入纯空格回车后行为正确：提示「请输入搜索关键词」、未发起搜索；但输入框仍保留原来的空格（`25_search_whitespace_prompt.png`），不符合 `XY-PLAN-019 §3.3`「空词时归一化为空串/提示」。

**根因**
- `apps/reader-desktop/src/bindings/search.rs` 的 `execute_search` 空词分支在 `normalize_search_query` 返回 `None` 后清代次/详情/结果并设置消息与 `state="prompt"`，但未把输入框绑定值 `window.set_search_query(...)` 设为空串；非空分支已有 `set_search_query(query.clone())`。

**修复设计（`bindings/search.rs` 空词分支）**
- 在空词分支中调用 `window.set_search_query("".into());`，并注释说明「GAP-010/N3：空白关键词归一化为空串，清空输入框并保留提示」。
- 保留现有 `normalize_search_query` trim 判断、代次递增、`clear_search_detail`、`search_detail_keys.clear()`、`host.search_mut().reset()`、结果清空、消息「请输入搜索关键词」、状态 `"prompt"`、`sync_route_projection` 顺序不变；非空分支保持 trim 后写回输入框与 `prepare_search(&query)`。
- 不改 Feature/Host/用例；不改 `search_state_code` 测试口径；`bindings/search.rs` 当前 294 行，增加 2～3 行后仍 <400。

**验证**
- 主机 A：`cargo test -p xy-reader-app --test vs04_gap_fixes`（空词用例）、app lib、`b_find_and_add_book`/`u_p3_real_source_host`/`o_explore` 回归、fmt/两门禁、桌面 `cargo check --tests`；`normalize_search_query` 单测保持空白/制表换行→None。
- 主机 B：真实 UI 搜索页输入纯空格回车，确认输入框清空、消息「请输入搜索关键词」、不发起搜索、结果/详情清空；输入带前后空格关键词仍 trim 后写回并检索。

### 2.3 N2（P3，宽屏发现页空源态提示后分组 chips 下坠）

**主机 B 复核事实（`remote-b.md §4`，截图 02/03/32/40）**
- 宽屏 1280×800 发现页在尚未导入任何书源的空源态（`entries-status="empty"`、`entries.length == 0`）输入空回车后：`discover-search-error` 提示「请输入搜索关键词」出现在搜索框下方，但分组 chips（「全部」）从搜索框下方被推到页面中部偏下（y≈388，原无提示时 y≈195），提示与 chips 间约 150px 空白（`03_discover_empty_enter_hint.png` vs `02_discover_initial_empty.png`）。
- 有书源时提示 + chips + 源行紧凑排列正常（截图 40）；窄屏空源/有源态正常（截图 32 为有源态；空源窄屏未见下坠报告）。功能与提示文案正确，仅宽屏空源态布局分配受影响。

**根因**
- `apps/reader-desktop/ui/components/DiscoverPanels.slint` 的 `DiscoverSourcesPanel` 根 `VerticalLayout` 在空源态没有 `vertical-stretch` 子项（`ScrollView` 仅在 `entries.length > 0` 时存在）；新增提示 `Text` 后，布局剩余高度被 `FlexboxLayout`（分组 chips）参与拉伸/重分配，造成 chips 下移；有书源态由 `ScrollView` 吸收剩余高度，所以正常。

**修复设计（`DiscoverPanels.slint`，仅布局约束与透明占位）**
- 对搜索提示 `Text` 与分组 `FlexboxLayout` 显式设置 `vertical-stretch: 0;`，确保提示和 chips 保持自然高度、紧邻搜索框纵向排列。
- 在空源态（`entries.length == 0`）的空态内容（loading/empty/error `ContentEmptyTip`）之前增加一个透明 `Rectangle { vertical-stretch: 1; background: transparent; }`，由显式占位吸收剩余高度，保持 chips 在上方、空态内容仍在面板下部（与既有空源视觉一致），不影响有书源 `ScrollView` 布局和窄屏。
- 不改 `ExploreUi`/Binder/Feature、不改提示文案/颜色/字号（沿用 `Theme.font-ui`/`Theme.font-caption`/`Theme.danger`）、不处理 GAP-012 切源清错；预计 `DiscoverPanels.slint` 654→约 664 行（新文件/既有棘轮未限制该文件，仍保持可编辑规模）。

**验证**
- 主机 A：`ui_gate`/`engine_gate`、桌面壳 fmt、`cargo check --tests`；核对空源/有源/窄屏/宽屏与 loading/error 分支。
- 主机 B：真实 UI 宽 1280×800 + 窄 720×520：无书源空态回车提示后 chips 紧跟提示下方、无大段空白；无提示空态与有书源提示态（40）布局不回退；发现源加载失败/加载中空态仍显示在面板下部；发现→搜索空回车跳转提示正常。

---

## 3. 必须遵守的文档规范与原型依据

| 类别 | 依据 | 本轮落地约束 |
|---|---|---|
| 架构分层 | `XY-ARCH-005 v1.2 §1/§7.B`、`XY-ARCH-008 §3/§5`、`XY-IMPL-004` | Slint 只做属性/回调/纯展示；N1/N2 是布局约束与状态可见性，不增加业务分支；N3 由 Binder 归一化输入，Feature/Host 不感知空白输入。 |
| 目录/文件长度/门禁 | `XY-ARCH-007 v2.0 §2.6/§2.8/§4.1/§4.3`、`XY-ENG-002`、`tools/engine_gate.py` v1.6 | 新文件 ≤400 行；`bindings/search.rs` 294→<300 行；`app.slint` 保持 742 行（≤760）；`SearchPage.slint` 仅少量增加；`DiscoverPanels.slint` 仅布局行；不改门禁脚本/依赖/迁移。 |
| 错误与状态一致性 | `XY-ARCH-011 v1.1 §3.1/§3.2/§4/§5.1`、`XY-SPEC-003 v1.5 §2.13` | N3 归一化不改变安全中文提示、代次取消、旧结果/详情清理语义；N1 错误态不得回退 OBS-008（不显示空结果占位/示例源说明）；`SourceFailure`/`ReadingError` 文案口径不动。 |
| UI 视觉/原型 | `XY-DESIGN-004 v1.2`、`XY-DESIGN-005 v1.0 §2.2/§2.3/§3.1`、`XY-DESIGN-006`、`XY-PLAN-016`、最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` | 只恢复布局顺序与紧凑排列，保持纸墨双栏/窄屏结构、`Theme.*` token、无硬编码颜色/字号；不改页面视觉与原型功能结构；`BookDetailPage.slint` 不动。 |
| 测试/资源 | `XY-ARCH-011 §6/§9`、`XY-ENG-002` | 失败路径/无搜索/清空旧结果与详情必须可验证；cargo 全串行 `--offline -j 1`；两台主机无 swap；内存/时间为估算，不作性能验收。 |
| 跨主机协作 | 既有协作约定 | 只推 `task/*`；禁止直接推 `main`（主机 A 在独立干净集成工作树合并后快进推送）；禁止 force push/改写已推送历史；主机 B 只推证据分支不改业务代码；证据统一放 `docs/test/evidence/vs04-gap-fix-20261227/`；root 权限测试 `nobody` 复验如实登记。 |

---

## 4. 涉及文件与边界

| 文件 | 现状 | 本轮改动 | 约束 |
|---|---|---|---|
| `apps/reader-desktop/ui/pages/SearchPage.slint` | 152 行 | N1 错误态透明弹性占位 | 不改属性/回调/视觉 token；估计 ≤160 行 |
| `apps/reader-desktop/src/bindings/search.rs` | 294 行 | N3 空词分支 `set_search_query("")` + 注释 | 不改业务状态机；保持现有单测 |
| `apps/reader-desktop/ui/components/DiscoverPanels.slint` | 654 行 | N2 提示/chips `vertical-stretch: 0` + 空源态透明弹性占位 | 不改属性/回调/token；不改 GAP-012 |
| `docs/plan/XY-PLAN-020_..._v1.0.md` | 新增 | 本方案 | 本文档 |
| `docs/test/evidence/vs04-gap-fix-20261227/host-a/` | 已有 GAP 证据 | 新增 N1～N3 主机 A 日志/报告（单独文件名，不覆盖旧日志） | 主机 B 证据仍在其分支 `remote-b-*` |
| `docs/test/evidence/ui-backend-audit-20261227/{03_gap_register,06_vs04_audit,04_evidence_index,01_slice_audit_matrix,02_ui_delta_matrix}.md`、`XY-PLAN-019`、`XY-PLAN-017`、`XY-OVERVIEW-001`、README、总索引 | 规划态 | 同步 N1～N3 事实/方案/状态/证据索引 | 保留历史快照，追加状态同步；最终实施结果待修复与复核后回填 |

---

## 5. 主机分工、资源估算与验收

### 5.1 主机分工

| 主机 | 资源 | 本轮任务 | 不做 |
|---|---|---|---|
| 主机 A | 2 vCPU / 3.9 GiB 无 swap | 记录/更新本方案与索引；在 `task/vs04-gap-fix-a` 追加 N1/N3/N2 修复提交；跑轻量测试/门禁/fmt/桌面 `cargo check --tests`；新增主机 A 证据；推送 `task/vs04-gap-fix-a`；后续独立干净工作树集成 | 不跑桌面壳链接测试/根全量（交主机 B）；不直接推 `main`；不 force push |
| 主机 B | 5 vCPU / 8.2 GiB 无 swap | 基于最新 `origin/task/vs04-gap-fix-a`（含 N1～N3 修复提交）建/更新复核分支，仅证据提交；跑桌面壳 build/test、根 workspace 全量（root 既有权限 1 项 `nobody` 复验）、fmt/两门禁；Xvfb 真实 UI 复验 N1/N2/N3 + 受影响主链路回归（宽 1280×800/窄 720×520 截图）；回传 `remote-b*` 新报告/日志/截图 | 不改业务代码/UI/测试；不推 `main`；不覆盖旧 `remote-b` 证据文件（新增独立命名） |

### 5.2 资源估算（排期用，非实测）

- 主机 A：增量修改 3 个小文件 + 轻量 `cargo test`/`cargo check --tests`，`--offline -j 1` 峰值内存约 2.5～3.5 GiB（`cargo check` 桌面壳测试占大头），预计 10～20 分钟；不链接桌面壳可避免 4 GiB 主机 OOM。
- 主机 B：复用缓存 `--offline -j 1` 桌面 build/test + 根全量 + Xvfb 截图，峰值内存约 6～7.5 GiB（8.2 GiB 无 swap 下避免并行 cargo），预计 25～40 分钟；截图新增约 8～12 张。
- 两台主机可并行：主机 A 轻量验证/文档与主机 B 复核（基于 A 最新提交）不冲突；合并前主机 A 集成工作树串行复验。

### 5.3 验收最小集

- 主机 A：`cargo fmt --all -- --check`；`cargo fmt --manifest-path apps/reader-desktop/Cargo.toml -- --check`；`python3 tools/ui_gate.py`；`python3 tools/engine_gate.py`；`cargo test -p xy-reader-app --test vs04_gap_fixes --offline -j 1`；`cargo test -p xy-reader-app --lib --offline -j 1`；`cargo test -p xy-reader-app --test b_find_and_add_book --test u_p3_real_source_host --test o_explore --offline -j 1`；`cargo check --tests --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1`。
- 主机 B：`cargo build --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1`；桌面壳 `cargo test --offline -j 1`；根 `cargo test --workspace --no-fail-fast --offline -j 1` + `nobody` 同二进制复验；桌面壳/根 fmt；两门禁；Xvfb 真实 UI 覆盖 N1/N2/N3 与空词/错误态/发现空态回归；`git diff --check`。
- 受限未执行项继续如实登记：Android NDK、fixture 200 源私有语料、托管 CI、真实外网书源（按主机 B 环境现状）。

---

## 6. 文档同步清单

1. 新增本文件 `docs/plan/XY-PLAN-020_VS04复核问题N1至N3修复方案_v1.0.md`。
2. `docs/plan/XY-PLAN-019_..._v1.0.md` 头部状态回填：GAP-008～011 + OBS-008 已实施并复核生效，N1～N3 进入 `XY-PLAN-020`。
3. `docs/test/evidence/ui-backend-audit-20261227/03_gap_register.md` 增补 N1/N2/N3 登记与当前状态（原 GAP-008～012/OBS-008 状态同步）。
4. `docs/test/evidence/ui-backend-audit-20261227/06_vs04_audit.md` 追加 §9：主机 A 实施/B 复核结论与 N1～N3 方案。
5. `.../04_evidence_index.md` 增补 §12：A 阶段/B 复核证据路径与 N1～N3 修复证据占位（修复完成后回填）。
6. `.../01_slice_audit_matrix.md`、`.../02_ui_delta_matrix.md` 增加状态同步补充（VS-04 实施/复核/N1～N3）。
7. `docs/plan/XY-PLAN-017...`、`docs/guide/XY-OVERVIEW-001...v1.7.md`、`README.md`、`00-项目文档总索引.md`（升 v4.96）追加状态与链接。
8. 整合阶段：创建/回填 `docs/engineering/XY-IMPL-060_VS04找书加书架缺口GAP-008至011修复实施记录_v1.0.md`，记录主机 A/B 最终实测、N1～N3 关闭、受限项与集成提交。

---

## 7. 未纳入项

- `GAP-012`（发现页切源旧错残留）：已移交 VS-16，不在本轮。
- `OBS-003`/`OBS-004②`/`GAP-004`：用户确认暂停，保留登记。
- `OBS-005`（历史路径）、`OBS-006`（`search-back-label` 未消费）、`OBS-007`（窄屏关闭详情代次）：不在本轮顺手修改。
- 跨主机协作流程、归档 tag、Android NDK、fixture 私有语料、托管 CI：不在本轮范围。

---

## 8. 可直接转发的主机提示词

### 8.1 主机 A（本机本轮执行）

> 请在 `/home/user/Doubao/chats/38461405970773506-vs04-gap-fix-a-20261227`（分支 `task/vs04-gap-fix-a`，基于 `b269e10`）追加 N1/N2/N3 修复：
> 1. 先读 `docs/plan/XY-PLAN-020_VS04复核问题N1至N3修复方案_v1.0.md` 与 `docs/test/evidence/vs04-gap-fix-20261227/remote-b.md §4`，并确认 `XY-PLAN-019`、`XY-ARCH-005/007/008/011`、`XY-DESIGN-004/005/006`、`XY-PLAN-016` 与最新整合原型约束；
> 2. N1：`apps/reader-desktop/ui/pages/SearchPage.slint` 在错误态（`results.length==0 && state=="error"`）补透明 `vertical-stretch:1` 占位，保留 OBS-008 隐藏空结果占位，宽/窄屏错误横幅不贴底；
> 3. N3：`apps/reader-desktop/src/bindings/search.rs` 空词分支增加 `window.set_search_query("".into())` 并加注释，保持提示/清旧结果/代次取消/不搜索；
> 4. N2：`apps/reader-desktop/ui/components/DiscoverPanels.slint` 给搜索提示文本与分组 `FlexboxLayout` 设 `vertical-stretch: 0`，空源态加透明弹性占位，宽屏空源提示后 chips 不下坠，有源/窄屏不回退；
> 5. 不改 schema/依赖/`app.slint`/`BookDetailPage.slint`/GAP-012 与暂停项；所有 cargo 串行 `--offline -j 1`；补注释；跑 fmt、`ui_gate`、`engine_gate`、`vs04_gap_fixes`、app lib、回归测试、桌面 `cargo check --tests`，将日志写入 `docs/test/evidence/vs04-gap-fix-20261227/host-a/n1n3n2-*`（不覆盖旧日志）并更新 `host-a-validation.md`；提交并推送 `task/vs04-gap-fix-a`（不推 main、不 force push），回报提交号/结果。

### 8.2 主机 B（基于主机 A 最新提交复核，仅证据提交）

> 请先 `git fetch`，基于最新 `origin/task/vs04-gap-fix-a`（包含 N1～N3 修复提交；不要用旧 `bf26521` 直接检查修复）创建/更新只读复核分支（如 `task/vs04-gap-fix-b-r2`，只允许新增证据，不改业务代码/UI/测试/schema/依赖）：
> 1. 阅读 `docs/plan/XY-PLAN-020_VS04复核问题N1至N3修复方案_v1.0.md`、`docs/test/evidence/vs04-gap-fix-20261227/remote-b.md`、`XY-PLAN-019` 与规范/最新整合原型；确认当前分支包含 `XINGYUE_DESKTOP_DATA_DIR` 等既有壳基线。
> 2. 受 N1～N3 影响的自动化（`--offline -j 1`，避免并发）：桌面壳 `cargo build --manifest-path apps/reader-desktop/Cargo.toml --offline -j 1`、桌面壳 `cargo test --offline -j 1`、根 `cargo test --workspace --no-fail-fast --offline -j 1`（root 既有权限 1 项以同一二进制 `nobody` 复验并如实登记，不宣称 root 全绿）、`cargo test -p xy-reader-app --test vs04_gap_fixes --offline -j 1`、根/桌面壳 fmt、`python3 tools/ui_gate.py`、`python3 tools/engine_gate.py`，保留完整日志。
> 3. Xvfb 真实 UI（宽 1280×800/窄 720×520）：复现 N1——用本地 `.test` 在线源或失败源触发搜索全失败错误态，确认错误横幅与「重试」紧邻搜索说明（不贴底）、错误态不显示「换个关键词再试试」空占位/示例源说明，宽/窄屏各截图；复现 N3——搜索页输入纯空格回车，确认输入框清空、提示「请输入搜索关键词」、无搜索/旧结果/旧详情清空，另验证带前后空格关键词 trim 后检索；复现 N2——宽屏发现页无书源空态回车提示出现后，确认「请输入搜索关键词」紧贴搜索框、分组 chips 紧跟其下无大段空白，对比无提示空态、有书源提示态（截图 40）、窄屏空态均不回退；顺带快速回归 GAP-008～011 + OBS-008。
> 4. 证据只新增至 `docs/test/evidence/vs04-gap-fix-20261227/remote-b-n1n3n2.md`、`remote-b-n1n3n2-*` 日志/DB 快照及 `remote-b-n1n3n2-screenshots/`（不覆盖旧 `remote-b*` 文件）；报告按 N1/N2/N3 分项给出通过/失败结论、截图编号、受限未执行项；仅提交并推送你的 `task/*` 证据分支（不推 main、不 force push），回报分支、提交号、自动化与真实 UI 结果。

---

## 9. 自查与变更记录

- 2026-12-27 v1.0：用户确认 N1、N3、N2 一起修；本文件整理主机 B 复核事实/根因/N1～N3 修复设计、文档与原型约束、主机 A/B 分工与资源估算、验收最小集、文档同步清单、可转发提示词；仅规划/文档更新，尚未改业务代码；后续按 §8.1 执行并在完成后回填证据与状态。
- 2026-12-27 v1.0（主机 A 实施完成）：`SearchPage.slint` 错误态透明弹性占位（N1）、`bindings/search.rs` 空词分支清空输入框（N3）、`DiscoverPanels.slint` 提示/chips 非拉伸 + 空源态透明占位（N2）已实施并加注释；根/桌面壳 fmt、`ui_gate`（742 0/0）、`engine_gate`（v1.6 0/0）、桌面 `cargo check --tests` exit 0；`vs04_gap_fixes` 3/0、app lib 30/0、回归 1/0、6/0、2/0；主机 A 证据日志 `docs/test/evidence/vs04-gap-fix-20261227/host-a/n1n3n2-*` 与 `host-a-validation.md §5`；状态更新为**主机 A 实施完成，主机 B 复核待执行**；VS-04 暂不判 A。
- 2026-12-27 v1.0（最终收口）：主机 B 二轮复核 `task/vs04-gap-fix-b-r2 @ bfcecfd`（22 张截图）确认 N1（宽 56/12/17、窄 54）、N3（20/27/55、trim 21/22）、N2（03/02/05/10/11）全部通过，GAP-008～011 + OBS-008 快速回归通过；自动化桌面壳 34 passed/2 ignored、根 418 passed/1 failed 既有 root 权限项 `nobody` 7/0 有效 419/0、`vs04_gap_fixes` 3/0、app lib 30/0、fmt/两门禁 0/0；独立干净集成工作树合并 `b4d840a`、`f6de6f0`，`XY-IMPL-060` 已创建并同步文档后推送 `main`；**N1/N2/N3 全部关闭，VS-04 判定为 A**；证据 `remote-b-n1n3n2.md`/`remote-b-n1n3n2-*`。