# XY-PLAN-031：engine_gate 四个超线文件治理方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-PLAN-031 |
| 日期 | 2026-12-31 |
| 状态 | 已实施（Wave 1～5，`XY-IMPL-088`）；本地 `engine_gate`/`ui_gate` 0/0；GitHub CI run `52892511489`：`**success**（`ci.yml` #99，run `52892511489`，job `fmt-test-gates` 11m 6s）` |
| 基线 | `task/adr0020-search-session-20261231`，`381a874`（含 `XY-PLAN-030` Phase 0 契约与策略常量；CI run `52881756040` 暴露 `engine_gate` 既有超线） |
| 上位依据 | `XY-ARCH-007 v2.0`（目录与文件粒度）、`XY-ARCH-013 v1.0`（可选浏览器验证组件契约）、`XY-ENG-001 v1.1`（代码与命名规范）、`XY-ENG-002 v1.1`（架构门禁与 CI）、`XY-ARCH-008 v1.0`（多平台 UI 架构）、`XY-PLAN-030 v1.0`（Phase 1 前置） |
| 触发问题 | `.github/workflows/ci.yml` 的 `引擎切片架构门禁（v1.6：11 crate + 2 壳）` 失败：`tools/engine_gate.py` 报 `errors=4`，阻断 `XY-PLAN-030` 按“CI 红不进下一阶段”继续 Phase 1 |
| 范围 | `tools/engine_gate.py` 基线中 4 个超线文件的职责拆分、门禁基线只降不升清理、测试/文档/CI 收口 |
| 实施记录 | [`XY-IMPL-088`](../engineering/XY-IMPL-088_engine_gate四个超线文件拆分与基线清理实施记录_v1.0.md) |
| 不包含 | 提高 `MIGRATED_OVER_400` 基线；放宽/关闭 G5 门禁；修改业务行为、公共 API、UI 约定；新增依赖、schema、Route/Overlay；处理其他存量超线文件 |

---

## 1. 问题现状

### 1.1 失败事实

`engine_gate.py` 当前版本 v1.6（members=15，目标 11 个 `xy-reader-*` + `apps/xy-doctor` + 3 个 spike）。G5 对目标 crate 与 `apps/reader-desktop` 执行统一行数规则：新文件 ≤400 行，`MIGRATED_OVER_400` 中的迁移旧文件按棘轮“不得增长”。当前存在 4 个失败项：

| # | 文件 | 当前行数 | 门禁阈值 | 超出 | 门禁口径 | 直接后果 |
|---:|---|---:|---:|---:|---|---|
| 1 | `crates/xy-reader-net/src/client.rs` | 423 | 400 | +23 | 新文件 ≤400 | `errors` +1 |
| 2 | `crates/xy-reader-platform/src/browser/assist.rs` | 486 | 400 | +86 | 新文件 ≤400 | `errors` +1 |
| 3 | `crates/xy-reader-app/src/features/explore/feature.rs` | 746 | 基线 478 | +268 | 迁移旧文件不得增长 | `errors` +1 |
| 4 | `apps/reader-desktop/src/bindings/explore.rs` | 1010 | 基线 795 | +215 | 迁移旧文件不得增长 | `errors` +1 |

### 1.2 根因判断

- **不是 `XY-PLAN-030` Phase 0 引入**：Phase 0 只新增 `xy-reader-model/src/search/session.rs`、`xy-reader-source/src/{policy.rs,deadline.rs}` 并扩展模型字段；4 个超线文件均未在本轮改动。GitHub CI run `52881756040` 中根 workspace fmt/test、桌面壳 fmt/build/test、`xy-doctor`、`ui_gate` 均通过，只在 `engine_gate` 失败。
- **旧基线停留在 M5-6 时点**：`feature.rs` 478、`bindings/explore.rs` 795 是 M5-6 冻结的迁移旧文件基线；后续 WIN-017～025（发现分类/书单每页 20 本/源卡/搜索流式等）和此前真实源接入把新逻辑直接追加到原文件，未同步拆分，导致超线。
- **新增文件越过 400 行**：`xy-reader-net/src/client.rs` 在代理客户端缓存、挑战求解/重试回注后达到 423；`xy-reader-platform/src/browser/assist.rs` 在 WebView2 组件 zip 安装、sidecar 求解后达到 486。
- **门禁是故意棘轮，不是误报**：`XY-ENG-002 v1.1` 明确“存量违规只降不升、修复后从基线删除、不得重新加入”；`XY-ARCH-007 v2.0` 明确新文件 ≤400 行、存量按棘轮。因此不能通过改大阈值或删除检查绕过。

### 1.3 影响

- CI 整体红：`engine_gate` 失败后，`200 源夹具校验` 与 `引擎基准骨架编译与冒烟` 被跳过，无法完成 `XY-PLAN-030` Phase 0 的全部门禁验证。
- `XY-PLAN-030` 规定“CI 红不进下一阶段”，Phase 1（搜索引擎会话语义与超时/背压）被阻塞。
- 若继续往这 4 个文件堆逻辑，超线会进一步扩大，后续拆分成本和回归风险更高。

---

## 2. 目标与原则

### 2.1 目标

1. 4 个文件全部拆分到 ≤400 行（不含迁移基线豁免），`python3 tools/engine_gate.py` 达到 `errors=0 warnings=0`。
2. 从 `tools/engine_gate.py` 的 `MIGRATED_OVER_400` 删除 `features/explore/feature.rs` 与 `bindings/explore.rs` 两项（只降不升），不新增基线条目。
3. 拆分全过程零行为变化：公共模块路径、函数/类型名、回调名、错误文案、异步代次/取消语义、UI 投影与 Slint 结构不变。
4. 不引入新依赖、不改 `Cargo.lock`/schema/Route/Overlay；不改 `XY-ARCH-008` 页面结构，`app.slint` 行数保持不变。
5. 每个拆分文件 ≤400 行；`mod.rs`/`lib.rs` 只做模块声明与重导出（遵守 `XY-ARCH-007 §2.8/§4.4`）；采用“原模块根文件 `*.rs` + 同名子模块目录”的方式保留模块路径，不把业务实现写进新的 `mod.rs`，也不创建新的“杂物文件”。

### 2.2 原则

- **按职责拆，不按行号硬切**：优先按业务域/技术能力分文件，不创建 `utils`/`helpers`/`common`/`misc`（`BANNED_STEMS`/`BANNED_DIRS` 禁止）。
- **先低风险后高风险**：先拆 `xy-reader-net`、`xy-reader-platform`，再拆 `xy-reader-app`、桌面 Binder；每波独立可回退。
- **门禁只降不升**：拆分前不修改基线；拆分完成且文件 ≤400 后才删除对应 `MIGRATED_OVER_400` 条目；不增加临时豁免或 `#[allow(dead_code)]`。
- **不改行为**：拆分只做代码搬移、可见性最小调整与必要 `use` 重排；若发现顺带缺陷，单独登记，不与结构拆分混在同一提交。

---

## 3. 文档与工程约束

### 3.1 文档规范

- 遵守 `XY-ARCH-007 v2.0`：按业务域/技术能力组织目录；新文件 ≤400 行；禁止万能文件命名；`xy-reader-*` 依赖方向与 crate 白名单不变；`mod.rs`/`lib.rs` 只做模块声明与重导出，**不得承载业务实现**；目录形态采用“保留原 `*.rs` 模块根 + 同名子目录”，不把现有 `client.rs`/`assist.rs`/`feature.rs`/`explore.rs` 改成带业务实现的 `mod.rs`。
- 遵守 `XY-ARCH-013 v1.0`：`xy-reader-platform/src/browser/assist.rs` 的公开函数与 `browser::assist::*` 路径必须保持；实施完成后在 `XY-ARCH-013 §3` 追加当前落位注记（测试迁至 `assist/tests.rs`，生产 API/路径不变），不改历史契约语义。
- 遵守 `XY-ENG-001 v1.1`：Rust 命名、模块导出、错误处理和格式化规范不变；不新增 `#![allow(dead_code)]`、不新增吞错、不新增无意义转发函数。
- 遵守 `XY-ENG-002 v1.1`：G5 门禁与 `MIGRATED_OVER_400` 按“只降不升”执行；任何例外必须走 ADR 并带期限/退出条件，本方案不申请例外。
- 遵守 `XY-ARCH-008 v1.0`：`apps/reader-desktop` 仅做只读投影与回调整合；拆分后 Binder 仍不得复制业务状态机；不新增/修改 Slint 页面、Route、Overlay、global 属性或回调名。
- 实现前先核对本方案与现行 `XY-SPEC-003 v1.6`、`XY-ARCH-007/008/010/011`；本方案不改接口契约，无需升版 `XY-SPEC-003`；若拆分中必须调整公共接口，先停手并按“先规范后实现”升版规范，不得顺手改。
- 实现完成后必须新建实施记录 `XY-IMPL-088`（拟名），同步 `XY-PLAN-031` 状态、`XY-PLAN-030` 前置状态、`00-项目文档总索引.md` 与证据目录 `docs/test/evidence/engine-gate-20261231/`；如 `XY-ENG-002` 正文记录了旧基线数量，追加当前状态注记（不改历史快照）。

### 3.2 代码约束

- 不新增依赖、不改 `Cargo.lock`、不改数据库 schema/迁移、不改网络协议/配置格式。
- 每个新文件 ≤400 行（含测试/注释/空行，按 `engine_gate.py` 统计口径）；避免刚好卡线，目标每个文件 120～350 行。
- 保留原模块公开路径：采用“原模块根 `*.rs` + 同名子模块目录”，通过根文件的 `mod`/`pub(crate) use` 维持原调用路径（例如 `bindings::explore::install_explore_callbacks`、`browser::assist::component_status`、`NetClient` 的公开方法），调用方不批量改路径；不把业务实现搬进 `mod.rs`。
- 可见性最小化：子模块需要访问父模块私有字段时用 `pub(super)`；不得把内部类型整体 `pub` 外泄。
- 测试随模块搬迁：已有 `#[cfg(test)]` 不删除、不改断言；跨模块测试辅助函数保持原名/路径或加 `pub(super)`。
- 并发工作区保护：实施时只暂存本方案列出的文件；不得把工作区中其他 `reader-desktop` 未提交改动混入本方案提交。

### 3.3 验证位置约束（GitHub 优先）

- 本地 3.9 GiB 环境不跑完整 workspace/桌面链接；只跑 `cargo fmt --all -- --check`/`cargo fmt --all`、必要的单 crate `cargo check/test`、`python3 tools/engine_gate.py`、`python3 tools/ui_gate.py`、`git diff --check`。
- 完整根 workspace fmt/test、桌面壳独立 fmt/build/test、`xy-doctor`、`ui_gate`、`engine_gate`、200 源夹具与 bench 骨架由推送后的 `.github/workflows/ci.yml` 验证。
- 不推送 `build-linux-*`/`build-win-*` 构建标签（本轮无产物构建需求）。证据口径：未实际运行的项目写“未运行/由 CI 验证”，不得写“预计通过”。

---

## 4. 解决方案

### 4.1 Wave 1：`xy-reader-net/src/client.rs`（首选，最低风险）

**目标**：423 → ≤400，建议目标 ≈330 行；把“代理客户端缓存/构造”从请求主流程中拆出。

**模块落位**（保留 `crates/xy-reader-net/src/client.rs`，符合 `XY-ARCH-007 §2.8` 的顶层文件列表；不改成 `client/mod.rs`）：

```text
crates/xy-reader-net/src/
├── client.rs              # 模块根：NetClient/ClientInner、new*/fetch/fetch_attempt 与公开方法（≤330 行）
└── client/
    └── proxy_cache.rs     # ProxiedCache、client_for、cached_proxy_client 及 proxy client 构造
```

> 命名说明：顶层已有 `crates/xy-reader-net/src/proxy.rs`（全局代理策略，Wave 4/CHAIN-04），子模块命名为 `client/proxy_cache.rs` 避免与 `proxy.rs` 混淆。

**迁移内容（按当前代码语义）**：

- `ProxiedCache` 结构（当前约 L46–50）。
- `NetClient::client_for`（L87–107）与 `cached_proxy_client`（L108–134）。
- `proxy_cache.rs` 通过 `super::*` 访问 `NetClient`/`ClientInner` 私有字段；必要时仅调整字段 `pub(super)`。
- `client.rs` 保留 `NetClient` 公开 API、`new/new_with_proxy/with_challenge_solver/new_with_cookies/new_with_cookies_and_proxy/proxy_handle/config/cookies/fetch/fetch_attempt`，顶部加 `mod proxy_cache;`；`lib.rs` 对外导出不变。

**验收**：`cargo test -p xy-reader-net --lib`（或等价单测）通过；`client.rs` 不再命中 G5；`engine_gate` 错误数 4→3。

### 4.2 Wave 2：`xy-reader-platform/src/browser/assist.rs`

**目标**：486 → ≤400，拆为组件管理、sidecar 求解与测试三个子模块；保持 `xy-reader-platform::browser::assist::*` 路径。

**模块落位**（保留 `crates/xy-reader-platform/src/browser/assist.rs`，遵循 `XY-ARCH-013 §3` 的公开落位；本波仅迁出测试，最小改动满足 ≤400）：

```text
crates/xy-reader-platform/src/browser/
├── assist.rs          # 模块根：保持原有生产函数/类型/公开 API（约 368 行）
└── assist/
    └── tests.rs       # 当前 #[cfg(test)] 测试整体迁出（约 118 行，≤400）
    (其余 browser 文件不变)
```

**迁移内容**：

- `assist.rs`：保留 `BrowserAssistComponentStatus`、`component_binary`、`webview2_runtime_available`、`component_status`、`install_component`、`install_component_bundle`、`copy_loader_if_present`、`uninstall_component`、`SidecarBrowserSolver`、`impl BrowserSolver`、`component_browser_solver` 及 `SidecarInput`/`SidecarOutput` 全部生产代码；末尾改为 `#[cfg(test)] mod tests;`。
- `assist/tests.rs`：当前 `mod tests`（约 L369–486）整体迁出，使用 `use super::*;`；测试保持原断言、mock sidecar、取消/超时与非法 scheme 覆盖；不删除任何测试。
- 不改成 `assist/mod.rs`，不拆生产函数路径；`browser/mod.rs` 的 `pub mod assist;` 与所有 `browser::assist::*` 调用不变。

**验收**：`xy-reader-platform` 的 browser/assist 单测通过；`browser/mod.rs` 调用点零改名；`engine_gate` 错误数 3→2。

### 4.3 Wave 3：`xy-reader-app/src/features/explore/feature.rs`

**目标**：746 → ≤400，按“源/分组选择、分类与书单加载、入口分页与结果应用”拆出；保留 `feature.rs` 模块根与既有 `mod refresh;`。

**模块落位**：

```text
crates/xy-reader-app/src/features/explore/
├── feature.rs          # 模块根（保留原路径）；声明 mod selection/books/entries/refresh；ExploreFeature 字段、new/state/snapshot/load 等核心入口（≤400，目标 ≤300）
└── feature/
    ├── selection.rs    # set_group_filter/toggle_source/select_source/set_pinned/update_source/
    │                   # open_search/begin_select_source/begin_toggle_source/begin_refresh_source
    ├── books.rs        # select_category/refresh_books/retry_books/load_more_books/
    │                   # begin_select_category/begin_refresh_books/begin_load_more_books/
    │                   # finish_categories/finish_books/finish_refresh_message/
    │                   # load_categories_for/load_books_page/apply_books_page/
    │                   # sync_selected_books_status/clear_selected_category/clear_selection
    ├── entries.rs      # visible_entry_total/visible_entries/load_more_entries/
    │                   # reset_entry_limit/apply_entries/reload_entries_after_write
    └── refresh.rs      # 既有子模块保持不动/仅随父模块路径调整
```

**迁移约束**：

- 保留 `feature.rs` 作为模块根（与现有 `mod refresh;` + `feature/refresh.rs` 的组织一致），**不改为 `feature/mod.rs`**；`ExploreFeature` 结构体字段与状态留在 `feature.rs`；子模块通过 `impl ExploreFeature` 分块实现。Rust 子模块可访问父模块私有字段，若编译器要求则仅对具体字段加 `pub(super)`，不整体 `pub`。
- 公共方法名、返回类型、状态迁移、`ExploreState` 字段、`BOOK_PAGE_SIZE`/`ENTRY_PAGE_SIZE` 常量值均不变。
- 拆分前先用 `cargo test -p xy-reader-app --lib`（或既有 explore 相关测试）建立基线；拆分后必须跑同一测试集。若单 crate 本地链接受限，以轻量 `cargo check -p xy-reader-app --lib` 与 GitHub CI 结果为准，并如实写证据。
- 新增子模块文件均按 `XY-ARCH-007` 业务职责命名，不创建 `utils.rs`/`helpers.rs`；`features/explore/mod.rs`（父目录模块声明）保持只声明/重导出，不把业务逻辑搬回 `mod.rs`。
- 拆分完成且 `feature.rs` ≤400 后，从 `tools/engine_gate.py::MIGRATED_OVER_400` 删除 `"crates/xy-reader-app/src/features/explore/feature.rs": 478`，不保留双基线。

**验收**：explore 相关测试通过；`feature` 目录内所有 `.rs` ≤400；`engine_gate` 错误数 2→1。

### 4.4 Wave 4：`apps/reader-desktop/src/bindings/explore.rs`

**目标**：1010 → 主模块 ≤400，拆出模型投影、后台任务启动、编辑表单、回调注册；保持 `bindings::explore::*` 调用路径。

**模块落位**：

```text
apps/reader-desktop/src/bindings/
├── explore.rs        # 模块根（保留原路径）：常量、apply_explore_state、close/open 路由视图、
│                     # open_explore_books/open_search_from_discover/open_explore_book、
│                     # resume_explore_exit、sync_explore_ui_layout（≤400，目标 ≤260）
└── explore/
    ├── models.rs     # apply_models_to_ui、ExploreFeatureView（约 L14–201，≤400）
    ├── spawn.rs      # spawn_categories_load、spawn_books_load、begin_source_selection（约 L220–359）
    ├── editor.rs     # explore_form_baseline/is_explore_form_dirty/close_explore_editor/open_explore_editor/
    │                 # save_explore_editor、refresh_source_after_pin_error（约 L526–663）
    └── callbacks.rs  # install_explore_callbacks（约 L664–1005；当前约 342 行，单文件 ≤400）
```

**迁移约束**：

- 保留 `bindings/explore.rs` 作为模块根（不改为 `bindings/explore/mod.rs`）；用 `mod models; mod spawn; mod editor; mod callbacks;` 与必要的 `pub(crate) use` 保持 `explore::install_explore_callbacks`、`explore::open_explore_books` 等公开(crate)路径；调用方不改名，符合 `XY-ARCH-008` 的 `bindings/<feature>.rs` 入口约定。
- `install_explore_callbacks` 只搬位置不重写闭包/代次校验/错误提示；若该函数未来超过 400，再按“源操作 / 书单操作 / 编辑表单 / 导航”二次拆，不与本轮混改。
- 不触碰 Slint 文件、窗口状态字段、`RequestGenerations` 语义；未提交的 `reader-desktop` 其他改动不进入本方案提交。
- 拆分完成且 `bindings/explore.rs` ≤400 后，从 `engine_gate.py::MIGRATED_OVER_400` 删除 `"apps/reader-desktop/src/bindings/explore.rs": 795`。

**验收**：桌面 `cargo fmt -- --check`、`cargo check`、`cargo test --no-fail-fast` 由 GitHub CI 验证；`ui_gate` 0/0 且 `app.slint` 行数不变；`engine_gate` 错误数 1→0。

### 4.5 Wave 5：门禁基线清理、CI 与文档收口

1. 确认 4 个文件均 ≤400，且相关测试目录/新子模块文件全部 ≤400：
   - `python3 tools/engine_gate.py` 期望 `errors=0 warnings=0`；
   - `python3 tools/ui_gate.py` 期望 `errors=0 warnings=0`、`app.slint` 行数不增；
   - `cargo fmt --all -- --check`、`git diff --check` 通过。
2. 删除 `MIGRATED_OVER_400` 中两条已达标基线（只降不升），不再新增基线。
3. 若选择独立分支：建议 `task/engine-gate-debt-20261231` 基于 `task/adr0020-search-session-20261231 @ 381a874`，4 个 Wave 可分提交；全部通过后合并/快进到 Phase 0 分支再推送 GitHub，触发新的 `ci.yml`。
4. 通过 GitHub Actions 核对：根 workspace fmt/test、桌面壳 fmt/build/test、`xy-doctor`、`ui_gate`、`engine_gate` 全绿；200 源夹具校验保持“无私自语料则跳过”；bench 骨架编译与冒烟不再因前序失败被跳过。
5. 新建 `XY-IMPL-088` 记录每波文件、行数变化、测试命令/数量、CI run 编号与结论；同步 `XY-PLAN-031` 状态、`XY-PLAN-030` Phase 1 前置解除说明、`00-项目文档总索引.md` 顶部快照与计划表行、`XY-ENG-002` 当前基线注记、`XY-ARCH-013 §3` 浏览器 assist 当前落位补充（测试迁至 `assist/tests.rs`，API/路径不变）；证据落 `docs/test/evidence/engine-gate-20261231/`。
6. 只有 GitHub CI 的 `engine_gate` 转绿后，才解除 `XY-PLAN-030` Phase 1 的前置阻塞。

---

## 5. 验收矩阵

| 检查项 | Wave 1 | Wave 2 | Wave 3 | Wave 4 | Wave 5/CI |
|---|---|---|---|---|---|
| `client.rs` + `client/proxy_cache.rs` ≤400 且不命中 G5 | 必须 | 保持 | 保持 | 保持 | 必须 |
| `assist.rs` + `assist/tests.rs` ≤400，API 路径不变 | 不涉及 | 必须 | 保持 | 保持 | 必须 |
| `feature.rs` + `feature/*.rs` ≤400 且从基线移除 | 不涉及 | 不涉及 | 必须 | 保持 | 必须 |
| `bindings/explore.rs` + `explore/*.rs` ≤400 且从基线移除 | 不涉及 | 不涉及 | 不涉及 | 必须 | 必须 |
| `engine_gate.py` errors | 4→3 | 3→2 | 2→1 | 1→0 | **0/0** |
| `ui_gate.py` | 0/0 | 0/0 | 0/0 | 0/0 | 0/0 |
| 公共路径/回调名/错误文案不变 | 必须 | 必须 | 必须 | 必须 | 必须 |
| 无新依赖/`Cargo.lock`/schema/Route/Slint 变更 | 必须 | 必须 | 必须 | 必须 | 必须 |
| GitHub `ci.yml` 全绿 | — | — | — | — | 必须（未跑不得写通过） |

---

## 6. 风险与回退

| 风险 | 缓解 |
|---|---|
| 子模块访问私有字段导致可见性放宽 | 仅 `pub(super)` 到必要字段；不整体 `pub`；以 `cargo check`/CI 编译错误驱动最小调整 |
| `mod.rs`/模块根膨胀或违反“只声明/重导出” | Wave 1/2/3/4 保留原 `client.rs`/`assist.rs`/`feature.rs`/`explore.rs` 作为模块根并设目标上限（≤330/≤368/≤400/≤400）；不新建带业务实现的 `mod.rs`；超限继续按职责拆，不堆导入/转发 |
| 拆分误改行为/异步代次/取消 | 只搬代码，不改函数体逻辑；每波单独提交，保留原测试断言；发现问题另开记录 |
| 并发工作区把无关改动带入提交 | 实施只 `git add` 本方案文件；开始前检查 `git status`，不 clean/不覆盖他人未提交改动 |
| 门禁删除与拆分不同步 | 基线删除必须在文件 ≤400 的同一批收口提交中完成；此前保持原基线，不提前删 |
| 仅本地测试不足 | 本地只做轻量检查；完整验证以 GitHub CI 为准，未通过不得写“通过” |

回退：4 个 Wave 各自独立提交，任一 Wave 出现行为/编译回归时只回退该 Wave 的提交，保留其他已通过拆分；若整批失败，整体回退到 `381a874` 后重新拆分。回退不会改变任何业务配置或数据库状态（本方案无 schema/持久化变更）。

---

## 7. 开放项/待确认

1. 是否接受“4 个文件全部拆到 ≤400 并从 `MIGRATED_OVER_400` 移除两条基线”的口径（本方案默认推荐）；若希望只修 CI 而不拆，需要另立 ADR 调高基线并注明期限/退出条件，不属本方案。
2. Wave 3 `xy-reader-app` 与 Wave 4 桌面 Binder 的本地单测受 3.9 GiB 链接容量限制时，是否直接以 GitHub `ci.yml` 作为最终验收依据（默认是；本地只跑 `cargo check`/`engine_gate`/`ui_gate`）。
3. 实施分支选择：已在 `task/adr0020-search-session-20261231` 落地（提交 `c771d17`），`XY-IMPL-088` 与 CI 证据按本方案收口。
