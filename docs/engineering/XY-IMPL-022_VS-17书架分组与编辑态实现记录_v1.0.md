# XY-IMPL-022：VS-17 书架分组与编辑态实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-IMPL-022 v1.0 |
| 日期 | 2026-12-25 |
| 切片 | VS-17 书架分组与编辑态（P1，主路径 B） |
| 依据 | `XY-PLAN-006 v1.1 §4 VS-17`、`XY-PLAN-007 v1.3 §2`、`XY-ARCH-005 v1.2`、`XY-ARCH-007 v1.2`、`XY-ARCH-008 v1.0`、`XY-ARCH-011 v1.0`、`XY-SPEC-003 v1.4`、`XY-SPEC-006 v1.0`、`XY-SPEC-007 v2.1`、`XY-DESIGN-004 v1.2`、`XY-DESIGN-005 v1.0`、`XY-DESIGN-006 v1.0`、`XY-AUDIT-002 v1.0` |
| 结论 | Core/Data/Platform/Feature/Host/UI/Binder 闭环完成；`R2-02` 根壳页面模型分组完成，迁移 `0011_normalize_book_groups.sql` 登记 schema v11；自动化测试、构建、`ui_gate.py` 与 Xvfb 720×520/960×620/1280×800 实测通过；已知边界见 §7 |

## 1. 范围与交付

- **R2-02 拆分**：`ui/app.slint` 819 → **623 行**；页面属性/回调迁入 `ui/page_ui.slint` 的 9 个 exported global；根窗口仅保留 `layout-class/current-route/search-detail/sub-has-articles/sub-has-reader/active-destination` 6 个属性与 6 个壳回调，Rust 经 `src/ui_model.rs` 的 `WindowUiExt` 转发访问；`tools/ui_gate.py` 上限由 819 降为 **760**。
- **分组模型**：内置「全部」「默认」为虚拟只读汇总（`BookGroupSummary`，`id=None`、`group_code="all"/"default"`、`sort_order=-2/-1`）；自定义分组支持新建/重命名/上移下移/删除；名称 trim 后非空、Unicode 标量 ≤12、拒绝保留名「全部/默认」与重名；删除分组不删书，仅删成员关系并回退当前筛选到「全部」。
- **S17 选择模式与批量编辑**：顶栏「取消 / 已选 N 项 / 全选」；卡片复选框、全选/取消全选/退出；批量移动到分组（含移回「默认」）与批量删除（复用全局 `ConfirmDialog` 二次确认）；返回/Esc 优先退出选择；操作结果/错误显示在书架消息条。
- **置换顶与拖拽**：`BOOK_PIN_BASE = 1_000_000_000_000`，置顶判定统一 `manual_order >= BOOK_PIN_BASE`；新置顶单事务写 `max(BOOK_PIN_BASE, max+1)`（修复 12-2），取消写 0 且不改 `updated_at`（修复 12-3）；拖拽仅「全部」分组、非选择态、无搜索筛选时启用，置顶项不可作源/目标，落点按“移除源书后插入目标原槽位”写入 `BOOK_PIN_BASE-1-index`，单事务全量重排。
- **书籍信息与书架入口换源**：卡片新增「信息」按钮；信息面板只读展示书名/作者/来源/目录数/进度（无进度显示「—」）/加入时间（固定 UTC+8 格式化为 `YYYY-MM-DD HH:MM`）；换源面板复用 Host `shelf_book_switch_candidates/switch_to`（组合 `FindBookSourceCandidates` + `SwitchBookSource`），保留 `book_id`、进度与书签。
- **路由与持久化**：新增 `Route::BookGroups`（code **15**，`page_id="S10"`，`active_destination=Shelf`）；`SavedNavigation`/`window-state.conf` 新增 `shelf_group_code`；`restore.rs` 支持路由 15 与分组筛选恢复，失效分组回退「全部」并给出提示。
- **订阅源网格视觉收口**：`SubscriptionSourcesPage.slint` 改为首字图标卡片网格（首字、名称、类型与地址、分组与刷新状态），不改订阅业务/数据；按可用内容宽度 `list-width` 分 3/2/1 列并预留 18px 滚动条空间。
- **M1 菜单与保留入口**：书架「更多 ⋮」承接「分组管理」「选择模式」，保留「书源管理」「规则中心」；顶部保留筛选/导入 URL；右键菜单维持 §3.1 口径（查看详情/置顶/删除）；不加入 `M2` 布局设置。

## 2. R2-02 根壳拆分记录

| 项目 | 拆分前（VS-16） | 拆分后（VS-17） |
|---|---:|---:|
| `ui/app.slint` 行数 | 819 | **623** |
| `ui/page_ui.slint` | — | 350 行 |
| 页面模型承载 | 根组件扁平属性/回调 | 9 个 exported globals |
| 页面属性 / 回调分布 | 全部在根组件 | `page_ui.slint` 167 属性 / 135 回调；根保留 **6 属性 / 6 回调** |
| `ui_gate.py` `app.slint` 上限 | 819（冻结） | **760**（只降不升；实测 623） |

| Global | 属性数 | 回调数 |
|---|---:|---:|
| `ShelfUi` | 32 | 33 |
| `SearchUi` | 30 | 21 |
| `ReaderUi` | 44 | 33 |
| `SubscriptionUi` | 15 | 13 |
| `HomeUi` | 6 | 7 |
| `BookmarkUi` | 4 | 5 |
| `RuleUi` | 23 | 13 |
| `MaintenanceUi` | 7 | 8 |
| `ConfirmUi` | 6 | 2 |

- `app.slint` 仅保留窗口/布局类、当前路由、路由归一化标记、主导航高亮、全局浮层装配与 6 个壳回调；页面组件按 `current-route` 分发并由各自 global 驱动。
- `src/ui_model.rs` 以 `WindowUiExt` trait 将 `window.set_*/get_*/on_*/invoke_*` 转发到对应 global，Binder 调用面保持不变；`#[allow(dead_code)]` 收窄在 trait 上，未使用文件级 `#![allow(dead_code)]`。
- 新增 `ShelfUi` 属性/回调（如选择模式、分组 Chips、移动选项、信息/换源面板、分组管理表单、拖拽 DataTransfer）均在 `page_ui.slint` 与 `ui_model.rs` 同步登记，根壳行数未增长。

## 3. 改动文件

**Core**（`crates/xy-reader-core/src/library/`，一模型/端口/用例一文件）
- 新增模型：`book_group_summary.rs`、`shelf_book_info.rs`、`group_name.rs`；
- 修改端口：`ports/book_group_repository.rs`（`list_group_summaries/create_group/rename_group/reorder_groups/delete_group/move_books_to_group/list_default_group_books` 等）、`ports/book_repository.rs`（`set_book_pinned/set_books_manual_order/delete_books`）、`book.rs`（`BOOK_PIN_BASE`）；
- 新增用例：`usecases/list_book_group_summaries.rs`、`create_book_group.rs`、`rename_book_group.rs`、`reorder_book_groups.rs`、`delete_book_group.rs`、`move_books_to_group.rs`、`batch_delete_books.rs`、`reorder_shelf_books.rs`、`load_shelf_book_info.rs`、`set_book_pinned.rs`、`load_book_group_books.rs` 及 `usecases/mod.rs`、`library/mod.rs`、`src/lib.rs` 导出；`reader/usecases/save_reading_progress.rs` 测试桩补端口方法。

**Data**（`crates/xy-reader-data/src/library/`）
- `source/book_group_store.rs`、`source/book_store.rs` 扩展窄 Store 端口；`repository/book_group_repository.rs`、`repository/book_repository.rs` 转发新能力；`mod.rs`/`lib.rs` 导出同步。

**Platform**（`crates/xy-reader-platform/src/database/`）
- 新增 `migrations/0011_normalize_book_groups.sql`；`migrations/mod.rs` 注册 version 11；
- `stores/book_group_store.rs`、`stores/book_store.rs`：分组 CRUD/重排/批量移动（单事务）、虚拟 id `"all"/"default"` 拒绝改写删除、`set_book_pinned` 同事务取 `max(manual_order)`、`set_books_manual_order` 单事务写 `PIN_BASE-1-index`、`delete_books` 单事务级联清理目录/进度/书签/分组成员；
- `database/tests.rs` 新增迁移规范化测试并补 schema v11 断言。

**Feature**（`crates/xy-reader-feature/src/bookshelf/`）
- `state.rs`：`BookshelfState`、`ShelfGroupFilter::{All,Default,Custom}`、`BookshelfUiSnapshot`；
- `feature.rs`：分组 CRUD/重排/筛选、`set_pinned`/`delete_book`/`refresh_summaries`、选择模式（`enter/exit_selection`、`toggle_select`、`select_all`、`clear_selection`、`move_selected`、`delete_selected`）、`drag_reorder`、`load_shelf_book_info/clear_shelf_info`、`operation_message/operation_error`；失败保留旧快照并返回错误；
- `mod.rs` 与 `feature/src/lib.rs` 导出同步。

**Host**
- `src/bootstrap.rs`、`src/lib.rs`：装配 `BookshelfFeature` 新端口与用例；新增 `shelf_book_switch_candidates(book_id)`、`shelf_book_switch_to(book_id, detail_key, now_ms)`；
- 新增集成测试 `tests/p_bookshelf_groups.rs`（5 项）；修改 `tests/k_bookshelf_management.rs`（`BOOK_PIN_BASE` 断言与不改 `updated_at`）、`tests/n_export_diagnostics.rs`（schema 10→11）、`tests/c_reading_resume.rs`、`tests/e_basic_maintenance.rs`。

**App（`apps/reader-slice`）**
- UI：新增 `ui/page_ui.slint`、`ui/pages/BookGroupsPage.slint`；修改 `ui/app.slint`（623 行）、`ui/pages/BookshelfPage.slint`（卡片「信息」按钮与 `min-height: 132px` 防滚动容器压缩重叠）、`ui/pages/SubscriptionSourcesPage.slint`（图标卡片网格与列数阈值）；
- Rust：`src/navigation.rs`（`Route::BookGroups=15/S10`，单测 0..=15）、`src/app_state.rs`（`active_group_code`、`shelf_info_book_id`、`shelf_switch_keys` 等）、`src/form_state.rs`（`PendingConfirm::{DeleteSelectedBooks,DeleteBookGroup}`）、`src/main.rs`、`src/ui_model.rs`（`WindowUiExt`）、`src/shell/window.rs`（`SavedNavigation.shelf_group_code` 读写、返回/Esc 顺序、前进到分组管理）、`src/bindings/bookshelf.rs`、`confirm.rs`、`restore.rs`、`subscription.rs`、`mod.rs`；
- `tools/ui_gate.py` 上限 819 → 760，更新注释。

## 4. 接口与迁移登记

- Core 新增模型：`BookGroupSummary { id: Option<String>, group_code: Option<String>, name, is_builtin, sort_order, book_count }`、`ShelfBookInfo { book_id, name, author, source_name, chapter_count, progress_chapter_title: Option<String>, progress_percent: Option<u8>, added_at }`；分组名校验常量 `MAX_BOOK_GROUP_NAME_CHARS=12`（以 `group_name.rs` 为准）。
- `BookGroupRepository` 新增：`list_group_summaries`、`create_group`、`rename_group`、`reorder_groups`、`delete_group`、`move_books_to_group`、`list_default_group_books`；`ensure_group` 同步拒绝空名/保留名/超长名。
- `BookRepository` 新增：`set_book_pinned(book_id, pinned)`、`set_books_manual_order(&[String])`、`delete_books(&[String])`、`delete_book(book_id)`。
- Host 新增：`shelf_book_switch_candidates`、`shelf_book_switch_to`；书架换源不改 Core 算法，仅按 `book_id` 组合候选与切换。
- 数据迁移：`0011_normalize_book_groups.sql`——将 `trim(name) IN ('全部','默认') OR trim(name)='' OR length(trim(name))>12` 的历史真实行改名为 `'旧分组-' || substr(id,1,8)`，**保留成员关系不删成员、不删书**；不 seed 虚拟内置行。schema 最新版本 **v11**；`book_groups/book_group_members/books` 仍在备份 `DATASETS`，无新增表。
- 文档同步：`XY-ARCH-005`（§2.1/§3/§4.2）、`XY-SPEC-003`（§2.12/§2.13）、`XY-ARCH-008`（§4.3/§11.1）、`XY-PLAN-006`（§2/§3/§4 VS-17 状态与第 7 项、R-2 表）、`XY-DESIGN-006`（§7 订阅源网格收口）、`XY-AUDIT-002`（头部状态/§4 R2-02/§8）、`XY-SPEC-007`（§4.2/§6/§7 迁移 0011 与 schema v11）、`XY-IMPL-020`（§12 补充记录）、`XY-ARCH-011`（§4 事务口径）、`XY-ENG-002`（ui_gate 冻结上限）、索引与 README 升 v4.31。

## 5. 测试与构建证据

| 命令 | 结果 |
|---|---|
| `cargo fmt --all --check`（根）与 `apps/reader-slice` `cargo fmt --all --check` | 通过 |
| `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host` | **84 passed / 0 failed**（较 VS-16 的 78 新增 6 项：Platform 迁移测试 1 项 + Host `p_bookshelf_groups` 5 项） |
| `cargo test --workspace` | **222 passed / 0 failed** |
| `cd apps/reader-slice && cargo test` | **12 passed / 0 failed**（导航 `Route` 0..=15 连续/唯一映射、布局类与浮层栈等既有单测） |
| `cd apps/reader-slice && cargo build` | 通过 |
| `python3 tools/ui_gate.py` | 通过：`app.slint=623 行；errors=0 warnings=0`（上限 760） |

新增/更新的自动化覆盖：
- Host `p_bookshelf_groups`（5 项）：内置虚拟分组与自定义分组 CRUD/校验（空名、超 12 字、重名/保留名、内置不可改删）、排序、重命名；选择批量移动/删除组保留书籍/移回默认/当前筛选回退；拖拽仅「全部」非选择/置顶边界/向下向上拖落点正确/`updated_at` 不变/重启顺序保持/`set_books_manual_order` 缺失 id 回滚；选择批量删除级联章节/进度/书签/分组成员且空选择或坏目标拒绝；书籍信息无进度/有进度的字段与进度百分比、书架入口换源候选/切换/进度书签保留/错误 key；
- Host `k_bookshelf_management`：置顶值 `BOOK_PIN_BASE`/`BOOK_PIN_BASE+1`/0 与 `updated_at` 不变；
- Platform `database::tests`：迁移 `0011` 重命名保留名（含带空格 `" 默认 "`）、空名、超长名并保留成员关系；
- Host `n_export_diagnostics`/`c_reading_resume`/`e_basic_maintenance`：schema 断言更新为 11。

## 6. 界面实测（Xvfb `:100` + Openbox，`docs/test/evidence/vs-17/`）

> 环境说明：共享 `:99` 上原有 Xvfb 会话在 `xdotool windowclose` 后出现异常（新进程约 1 秒退出）；本轮改用独立 `Xvfb :100 -screen 0 1920x1080x24 -nolisten tcp` + `openbox` 实测，避免误判应用崩溃。窗口客户区 720×520；`import -window <id>` 截图。

| 场景 | 实测结果 | 截图 |
|---|---|---|
| 720×520 书架初始 | 当前分组「全部」、分组 Tabs、筛选/导入 URL/更多 ⋮，卡片按钮「阅读/信息/置顶/删除」完整 | `shelf_720.png` |
| 720×520 多本书 | 3 本书纵向排列，`min-height:132px` 生效无重叠、间距正常 | `shelf_books_720.png` |
| 更多菜单 | 展示「分组管理/选择模式」并保留「书源管理/规则中心」 | `shelf_more_720.png` |
| S10 分组管理 | 虚拟只读「全部/默认」+ 新建输入 + 列表操作；新建空名显示中文错误「分组名称不能为空」 | `book_groups_720.png`、`book_groups_error_720.png` |
| S10 新建/重命名/删除确认 | 新建「待读/TO_READ」成功、重命名内联、删除触发 `ConfirmDialog`（不删书） | `book_groups_created_720.png`、`book_groups_rename_720.png`、`book_groups_delete_confirm_720.png` |
| 分组 Tabs 与计数 | 返回书架后 Tabs「全部 · 3 / 默认 · 3 / 待读 · 0」；筛选切换与自定义分组空态正确 | `shelf_tabs_720.png`、`restore_shelf_group.png` |
| S17 选择模式与移动 | 顶栏「取消 / 已选 N 项 / 全选」，卡片复选框；全选、移动到分组弹层、移动成功提示 | `shelf_selection_720.png`、`shelf_selected_720.png`、`shelf_move_menu_720.png`、`shelf_moved_720.png` |
| 批量删除确认 | 3 项已选下点击「删除所选」弹出确认「删除所选书籍，并清理其目录、进度与书签」，取消不删 | `shelf_delete_confirm_720.png` |
| Esc 退出选择 | 焦点进入窗口后按 Esc 退出选择模式回到普通书架（先于返回） | `esc_exit_selection2.png` |
| 拖拽排序 | 拖拽前 `第三本书 / 第二本书 / 星阅示例书`；将第一张卡向下拖到第二张位置后顺序为 `第二本书 / 第三本书 / 星阅示例书`（落点占目标原槽位）并提示「已保存书架顺序」 | `shelf_books_720.png` → `drag_after_final.png` |
| 书籍信息 | 显示书名/作者/来源/目录数/进度「—」/加入时间（UTC+8 格式化） | `shelf_info_720.png` |
| 书架入口换源 | 示例书仅 `SampleSource` 无备用源，面板显示「暂无其他可用书源」；真实切换由 Host 测试覆盖 | `shelf_switch_720.png` |
| route=15 恢复 | 在 S10 正常关闭写入 `window-state.conf` `route=15`；重启恢复分组管理页（含内置/自定义列表） | `restore_groups_route15.png` |
| 分组筛选恢复与回退 | 关闭时保存 `shelf_group_code=<自定义 id>`，重启恢复选中「待读」并显示过滤空态；将状态改为不存在的 id 后重启回退「全部」并提示「上次书架分组已不存在，已回到『全部』」 | `restore_shelf_group.png`、`restore_group_fallback.png` |
| 720×520 订阅源网格 | 独立页 2 列图标卡片，右列不贴边、无横向溢出（`list-width` 预留 18px） | `subscription_grid_720.png` |
| 960×620 / 1280×800 订阅源嵌入 | 双栏工作区左侧嵌入面板较窄，`list-width < 480px` 自动退回 1 列，卡片完整无溢出 | `subscription_grid_960.png`、`subscription_grid_1280.png` |

> 说明：`shelf_switch_720.png` 与 `shelf_info_720.png` 为同一示例书；真实换源切换与进度/书签保留由 Host `shelf_book_info_and_switch_source_keep_progress_and_bookmarks` 覆盖，未在 UI 中伪造候选。截图目录 `docs/test/evidence/vs-17/` 共 24 张。

## 7. 已知边界与不做项

1. **分组历史行**：迁移 `0011` 对历史保留名/空名/超长真实行采用**重命名保留成员关系**而非删除；重命名不保证与新校验重名时再次冲突（仅生成 `旧分组-<id 前 8 位>`）。`ensure_group` 自 VS-17 起拒绝保留名/空名/超长名，旧 `AddBookToShelf::execute_with_group` 兼容语义保留但受同一校验约束。
2. **订阅源网格列数**：实现按可用内容宽度 `list-width` 阈值分档（≥720px 3 列、≥480px 2 列、其余 1 列），不直接读取 `layout-class`；720 独立页实测 2 列，960/1280 双栏壳嵌入左栏因内容宽度不足实测为单列（无溢出）。计划原文“按 layout-class 2/3 列”在嵌入窄栏场景按可用宽度降级，已如实记录，不宣称 960/1280 显示 2/3 列。
3. **订阅源未读数**：`SubscriptionSourceItem` 当前展示首字图标、名称、类型与地址、分组与刷新状态，未新增未读数统计字段（不改订阅业务/数据；未读数需后端提供，不伪造）。
4. **信息面板时间**：`added_at` 固定按东八区（UTC+8）格式化；跨时区/本地时区展示未在切片刻意接入系统时区，已登记为当前采用口径。
5. **换源 UI 验证范围**：示例源没有第二书源，界面仅验证空候选提示；真实源切换/进度书签保留由 Host 集成测试覆盖，真实网络/JS 源仍未接入（同 VS-16 边界）。
6. **M2 布局设置与 M1 其余项**：`M2` 5 项（视图模式/网格列数/封面比例/排序/未读角标）归 P2，不在本切片；`M1` 仅承接「分组管理」「选择模式」，其余按现状保留/后续；右键菜单不含分组移动（走选择模式）。
7. **拖拽范围**：仅「全部」分组、非选择态、无搜索筛选时启用；自定义/默认分组与置顶项不参与拖拽；取消置顶写 0 归未手动排序区，按 `updated_at DESC` 排序，不承诺恢复置顶前位置。
8. **其他不做**：私密书架、系列收纳、批量下载、书架导入导出/WebDAV（P2）；多端同步、真实 Windows 实机 DPR/多显示器验收仍按既有计划后置。

## 8. 复核结论

- 边界：Core 模型/端口/用例一文件一职责（`XY-ARCH-007`）；Feature `bookshelf` 只依赖 Core 端口/用例与导航，不直连 SQL/Platform；UI 经 Host/Feature 调用，未新增 Platform/`xy-text` 直接依赖；`R2-02` 完成且 `app.slint` 623 行低于 760 上限。
- 数据：仅追加迁移 `0011`（无新表），保留成员关系不改备份 `DATASETS`；批量移动/删除/重排/置顶在 Platform 单事务内，失败回滚不破坏原书架；置顶阈值与取消置顶不改 `updated_at` 有 Host 测试锁定。
- 行为：分组 CRUD/只读内置/名称校验/删除回退/选择批量操作/拖拽排序/重启顺序与分组恢复/书籍信息/书架换源保留进度书签均通过自动化测试；720/960/1280 界面与 `ui_gate.py` 通过。
- 结论：**VS-17 单切片闭环完成，可进入 VS-18「缓存查看与维护补全」**；遗留与不做项见 §7。