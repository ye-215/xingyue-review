# VS-12 书架管理 · 阶段 2 垂直切片复核（主机 A 初检）

- 审计日期：2026-12-27
- 排查计划：`XY-PLAN-017`（UI 改造后端闭环与垂直切片复核排查）
- 切片：`VS-12 书架管理`（`XY-IMPL-013` 书架管理实现记录；叠加核对当前基线已并入书架页的 `XY-IMPL-022` VS-17 分组/选择/拖拽/信息/书架换源增量与 `XY-IMPL-046` Phase 2 书架卡片视觉收口；遵守 `XY-ARCH-005/007/008/009`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005`、`XY-DESIGN-006`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3` 与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` 书架段落）
- 主机 A 分支：`task/vs12-audit-a`（基线 `task/vs11-audit-a @ 34d93f0`；工作树 `/home/user/Doubao/chats/38461405970773506-vs12-audit-a-20261227`）
- 主机 B：当前仍不可用，本片完成后提供可转发提示词（§7），待主机 B 恢复后依次复核 VS-05～VS-12
- 本轮范围：**只读审计**——未改业务代码、UI、schema、依赖；新增审计文档与 `host-a/vs12_*` 证据
- 初检结论：**暂不判 A**；新增 `GAP-040`～`GAP-045`、`OBS-029`～`OBS-030`，待主机 B 真实 UI/自动化复核与用户确认修复批次；`OBS-003/OBS-004②/GAP-004` 暂停未动，`GAP-012` 仍移交 VS-16

## 1. 范围与不变量核对

`XY-IMPL-013`（旧写作阶段，旧路径 `Core/Data/Platform/Feature/Host/UI`，已映射当前 `crates/xy-reader-*` / `apps/reader-desktop`）按 `XY-DESIGN-004 §1.2`「首版可先做删除/置顶」收窄：置顶/取消置顶（后置顶排前、取消恢复原顺序、不修改 `updated_at`）；删除两步确认与级联清理；书架/分组统一 `manual_order DESC` 优先；操作提示与统一错误区。当前书架页已叠加 VS-17（分组/编辑态/拖拽/信息/书架换源）与 Phase 2 卡片视觉，本轮把当前书架页作为整体核对，对明确归属 VS-17/VS-13/VS-15 的未完成项只在 C 边界/OBS 记录，不重复扩判。

| 不变量 / 原型语义 | 源码 / 实测 | 结论 |
|---|---|---|
| 书架列表展示真实 `books`，统一 `manual_order DESC` 优先再业务顺序 | `book_store.rs:9` `list_books` `ORDER BY manual_order DESC, updated_at DESC, name ASC, id ASC`；`book_repository.rs:26-30` `list_bookshelf` 映射；分组查询 `book_group_store.rs:398-424` 同为 `manual_order DESC, updated_at DESC, name ASC, id ASC`（文档旧写 `m.sort_order`，实际以当前代码为准）；`k_bookshelf_management` 2/0、`p_bookshelf_groups` 5/0 通过 | 满足；分组查询实现与 `XY-IMPL-013 §2` 旧排序文字有小差异（E/OBS 文档漂移，见 §5 C） |
| 置顶排最前、后置顶在前、取消恢复且不改 `updated_at` | `SetBookPinned::execute`（`set_book_pinned.rs:16-24`）空 ID 拒绝、缺失报 `BookNotFound`；`book_store.rs:131-167` 单事务 `BOOK_PIN_BASE.max(max+1)`，取消写 0 不改 `updated_at`；`k_bookshelf_management::pin_moves_book_to_top_and_unpin_restores_original_order` 断言 `BOOK_PIN_BASE`/`BOOK_PIN_BASE+1`/0 与 `updated_at` 不变；探针 `pin_manual_order=1000000000000 pin_updated_at=200` | 满足 |
| 删除两步确认、空 ID 拒绝、缺失报错、级联清理目录/进度/书签/分组成员 | `BookshelfPage.slint:121-133,299-315` 右键菜单「删除」→ `confirm-delete-index` 卡片遮罩 →「确认删除」；`bindings/bookshelf.rs:556-600` 二次确认；`delete_shelf_book.rs` 空 ID 拒绝；`k_bookshelf_management::delete_book_removes_shelf_entry_and_cascades_progress_and_bookmarks` 2/0；探针删除后 `progress_exists=false bookmarks=0 book_exists=false chapters=0` | 数据级联满足；**但与最新整合原型“移出书架不会删除本地文件或阅读进度缓存”冲突，且 `content_cache_entries` 无外键产生孤儿，见 GAP-040** |
| 删除后重查刷新 `shelf_ids/shelf_pinned` 防索引错位 | `bindings/bookshelf.rs:575-586` 删除后 `refresh_shelf_view` → `shelf_items_with_query` 重建 `shelf_ids/shelf_pinned`，`confirm_delete_index=-1`；置顶/分组/搜索/选择切换路径都刷新 | 满足 |
| 书架搜索按书名/作者/来源名本地过滤，不写库 | `BookshelfPage.slint:451-466`；`bindings/bookshelf.rs:98-151` `load_filter_with_query`；`features/bookshelf/feature.rs:169-237`；`b_find_and_add_book` 既有覆盖，`shelf_items_with_query` 按当前 `active_group_code` 与 query 重载 | 过滤满足；**「收起」按钮在 query 非空时无效，见 GAP-041** |
| 当前书架页叠加 VS-17：分组 Tabs/分组管理/选择模式/批量移动删除/拖拽/书籍信息/书架换源/更多菜单 | `BookshelfPage.slint:1-703` 全部组件；`page_ui.slint:21-93` `ShelfUi` 35 属性/33 回调；`app.slint:191-244,255-269` 全部接线；`bindings/bookshelf.rs` 回调安装；`BookshelfFeature` 520 行；`p_bookshelf_groups` 5/0（分组校验/排序/重命名、批量移动删除、拖拽边界/重启、信息与换源） | 主链路静态/轻量通过；**置顶卡仍可拖拽/落点与报错原文见 GAP-042；错误文案见 GAP-043；删除确认穿透见 GAP-044；自定义分组空态文案见 GAP-045** |
| 更多菜单/卡片操作与最新整合原型一致（列表视图/排序/导入导出/本地书/书架管理弹层） | 最新原型 `ui-prototype-paper-ink-integrated-v1.html:2107-2113,3565-3583,3610-3645`；当前 `BookshelfPage.slint:585-615` 菜单仅「分组管理/书架管理/导入-URL/书源管理/规则中心」，`ShelfBookCard` 无独立进度/状态字段；`XY-IMPL-022 §7` 明确 M2 布局设置归 P2 不在 VS-17，`XY-IMPL-046 §2/§4` 明确 `ShelfBookItem` 不新增伪造字段；导入导出/本地书归 VS-13/VS-15 | 已登记边界（C）+ OBS-029，见 §5；不冒充后端能力，但需产品确认何时补齐原型项 |
| 错误提示安全中文、不得直出英文前缀/内部 ID | 探针：缺失置顶 `book not found: missing-vs12`；空 ID 删除 `invalid input: 书籍 ID 不能为空`；Feature 拖拽错误 `invalid input: 置顶书籍不可拖拽跨区排序`；`clean_error_text` 仅剥英文前缀，Binder 缺失置顶会显示 `missing-vs12`；`on_open_book`/`on_back_to_shelf`/`on_shelf_drag_reorder` 使用 `{error}`；`safe_error_text` 仅探索页在用 | **不满足** → GAP-043（GAP-042 关联报错） |
| UI 不直接接触 DB；不改 schema/依赖 | `BookshelfPage.slint` 纯 Slint；Binder 只经 `host.bookshelf_mut()`/`Host` 用例；迁移仍 `0001`～`0011`，`LATEST_SCHEMA_VERSION=11`；`Cargo.lock` 未改；本轮未改业务代码/UI/依赖 | 满足（C 边界） |

## 2. 五层链路静态核查

1. **Model / 端口**：`crates/xy-reader-model/src/library/book.rs` 含 `manual_order` 与 `BOOK_PIN_BASE=1_000_000_000_000`；`BookRepository` 端口提供 `list_bookshelf/get_book/upsert_book/replace_book_with_chapters/set_book_manual_order/delete_book/set_book_pinned/set_books_manual_order/delete_books`；`BookGroupRepository` 提供分组 CRUD/汇总/移动/默认组查询；`ShelfBookInfo`/`BookGroupSummary` 字段见 `XY-IMPL-022 §4`。
2. **UseCase**：`crates/xy-reader-app/src/library/usecases/`：`load_bookshelf.rs`（18 行）、`delete_shelf_book.rs`（22 行，空 ID 拒绝）、`set_book_pinned.rs`（28 行，空 ID/缺失失败）、`reorder_shelf_books.rs`（41 行，仅全部非置顶完整排列）、`batch_delete_books.rs`（26 行，空列表/重复/空 ID 拒绝）；`features/bookshelf/feature.rs`（520 行）组合 `load_filtered`（按 All/Default/Custom 查 + 本地关键词过滤 + 选中项裁剪）、`set_pinned`、`delete_book`、分组 CRUD/移动、选择模式、`drag_reorder`、`load_shelf_book_info`；`snapshot()` 汇总 summaries/filter/selection/shelf_info/message/error。
3. **Data / Store**：`crates/xy-reader-store/src/database/stores/book_store.rs`（365 行）`list_books` 统一排序、`set_book_pinned` 单事务、`set_books_manual_order` 单事务缺失即回滚、`delete_book` 单语句删除由 FK 级联（`0001` 的 chapters/read_progress/bookmarks、`0004` 的 book_group_members、`0009` 的 local_book_files；`content_cache_entries` 无 FK 不在级联内）；`book_group_store.rs`（444 行）内置虚拟汇总/自定义校验（trim 非空、Unicode≤12、拒绝全部/默认/重名）、删除不删书、移动单事务、分组列表排序 `manual_order DESC, updated_at DESC, name ASC, id ASC`；`book_repository.rs` 转发。
4. **Host / 装配**：`crates/xy-reader-app/src/host.rs` 暴露 `bookshelf()`/`bookshelf_mut()` 与 `shelf_book_switch_candidates`/`shelf_book_switch_to`；`bootstrap` 装配全部用例（既有 `k_bookshelf_management` 2/0、`p_bookshelf_groups` 5/0 验证）。
5. **Binder / UI**：`apps/reader-desktop/ui/pages/BookshelfPage.slint`（703 行）：`ShelfBookCard`（封面 3:4/圆角 14、右键菜单 5 项阅读/查看详情/书籍信息/置顶取消置顶/删除、DropArea/DragArea、确认遮罩 299-315、行内选中态、封面徽标/作者行重复置顶标记）、`ShelfGroupTab`、`BookshelfPage`（页头搜索/更多、搜索行 451-466、选择工具栏、分组 Tabs、消息/错误条、空态 512-539、Flexbox 卡片网格 541-575、更多菜单 585-615、移动分组弹层 617-650、书籍信息/换源 652-699）；`page_ui.slint:21-93` `ShelfUi` 属性/回调；`app.slint:191-244,255-269` 绑定；`bindings/bookshelf.rs`（1129 行）实现 `refresh_shelf_view`/`refresh_groups_view`/回调安装：`on_pin_book`（:500-552 读旧 `shelf_pinned`→`set_pinned`→刷新→消息）、`on_delete_shelf_book`（:556-600 二次确认→`delete_book`→刷新→清理反馈）、`on_open_book`（:412-436 异步打开，失败写裸 `{error}`）、拖拽（:917-960）、信息/换源（:963-1127，换源用 `clean_error_text` 而非 `safe_error_text`）。
   - 观察：`XY-IMPL-022 §1/§6` 写“卡片新增「信息」按钮 / 按钮完整”，当前 Phase 2 后 `ShelfBookCard` 无卡片表面按钮，操作统一在右键菜单/遮罩；最新整合原型卡片也是整卡点击，属于实现记录滞后（E/OBS 可随 GAP-004 类文档漂移口径，不单独判 D）。

## 3. 验证与证据（全部真实执行）

证据目录：`docs/test/evidence/ui-backend-audit-20261227/host-a/`

| 检查 | 命令/对象 | 真实结果 | 日志 |
|---|---|---|---|
| 书架管理集成回归 | `cargo test -p xy-reader-app --test k_bookshelf_management --offline -j 1`（与下项同命令执行） | **2 passed / 0 failed / 0 ignored**（置顶/取消置顶/缺失报错；删除级联/重复删除 false/空 ID 拒绝） | `vs12_tests.txt` |
| 书架分组/编辑态集成 | `cargo test -p xy-reader-app --test p_bookshelf_groups --offline -j 1` | **5 passed / 0 failed / 0 ignored**（分组校验/排序/重命名、批量移动删除、拖拽边界/单事务/重启、书籍信息/书架换源保进度书签） | `vs12_tests.txt` |
| App 层单测 | `cargo test -p xy-reader-app --lib --offline -j 1` | **30 passed / 0 failed / 0 ignored** | `vs12_tests.txt` |
| 临时只读探针 | 临时 `crates/xy-reader-app/tests/vs12_probe.rs`（已删源码，仅留日志） | **1 passed / 0 failed**；实测删除后缓存孤儿与进度清理、缺失置顶/空 ID/置顶拖拽错误原文、置顶 `manual_order/updated_at` | `vs12_probe.txt` |
| 格式 | 根 workspace `cargo fmt --check`；`apps/reader-desktop` 同命令 | 均 exit 0（临时探针删除后执行） | `vs12_format_and_gates.txt` |
| UI 门禁 | `python3 tools/ui_gate.py` | `app.slint=742 行；errors=0 warnings=0` | 同上 |
| 引擎门禁 | `python3 tools/engine_gate.py` | `v1.6 members=15 target_crates=11/11 shells=['apps/reader-desktop','apps/xy-doctor']`，errors=0 warnings=0 | 同上 |
| Schema | 迁移目录 + `LATEST_SCHEMA_VERSION` | `0001`～`0011`，`LATEST_SCHEMA_VERSION=11`，无 `0012+` | 同上 |

探针关键实测（原文摘录，非推测）：

- `before_delete book=… chapter=… cache_count=2`（打开书即写章节缓存 1 条 + 探针手工缓存 1 条）
- `after_delete cache_count=2 entries=[(Some("…"), Some("…"), "chapter"), (Some("…"), Some("…"), "chapter")]`（两条仍挂已删除 `book_id`/`chapter_id`）
- `after_delete blob_exists=true progress_exists=false bookmarks=0 book_exists=false chapters=0`（缓存行与 blob 保留成孤儿；进度/书签/目录被级联清理；本地文件本身未被删除但 `local_book_files` 关系行被 FK 级联）
- `missing_pin_display=Err("book not found: missing-vs12")`、`missing_pin_user_message=Err("book not found: missing-vs12")`
- `empty_delete_display=Err("invalid input: 书籍 ID 不能为空")`、`empty_delete_user_message=Err("invalid input: 书籍 ID 不能为空")`
- `pin_manual_order=1000000000000 pin_updated_at=200 pin_base=1000000000000`
- `drag_pinned_source_err_display=Err("invalid input: 置顶书籍不可拖拽跨区排序")`、`drag_pinned_target_err_display=Err("invalid input: 拖拽目标不可为置顶书籍")`；Feature `operation_error` 原值保留英文前缀

条件与限制：测试编译输出 `tests/support` 的 `dead_code` warning（未用辅助方法 `fail`/`fetches`），不影响结果；主机 A 4 GiB/2 vCPU 单线程 `--offline -j 1`（本轮 `k+p+lib` 命令约 3m31s，探针增量约 36s），未跑全 workspace 全量，未构建当前基线桌面壳真实 UI（无当前桌面构建产物；旧构建截图不作当前基线证据）；Android NDK、私有 fixture 语料、托管 CI、真实外网源未执行，不声称通过。

## 4. 缺口（GAP）

> 编号续既有：上一片 VS-11 到 `GAP-039`、`OBS-028`。本片新增 `GAP-040`～`GAP-045`、`OBS-029`～`OBS-030`。`XY-IMPL-013/022/046` 写于旧壳/旧路径阶段，旧路径与旧行数不记缺陷；当前书架页已含 VS-17 叠加交互，下列 042/044 属当前书架页可见的跨切片交互问题，建议在 VS-17 复核/修复批次一并收口，避免重复编号。

| 编号 | 级别/类别 | 位置 | 问题与证据 | 修复方向 |
|---|---|---|---|---|
| **GAP-040** | P2 / D+UI+E（删除/移出语义冲突 + 缓存孤儿） | `crates/xy-reader-app/src/library/usecases/delete_shelf_book.rs:20`；`apps/reader-desktop/src/bindings/bookshelf.rs:585`；`crates/xy-reader-store/src/database/stores/book_store.rs:127-134`；`0001_reader_slice_baseline.sql:103-120`；最新原型 `ui-prototype-paper-ink-integrated-v1.html:3615,3626`；`XY-DESIGN-004 §1.2`；`XY-IMPL-013 §1/§3`；探针 `host-a/vs12_probe.txt` | 最新整合原型书架管理明确「移出书架不会删除本地文件或阅读进度缓存」，toast 为「已将《…》移出书架」；当前 `DeleteShelfBook` 直接 `DELETE FROM books`，FK 级联清理 `chapters/read_progress/bookmarks/book_group_members/local_book_files`，Binder 提示「已从书架删除该书，相关进度与书签已清理」，且 `content_cache_entries` 无外键、删除后缓存行与 blob 全保留为孤儿。探针实测 `cache_count=2` 删除后仍 2 条挂旧 `book_id/chapter_id`、`blob_exists=true`，同时 `progress_exists=false bookmarks=0 chapters=0`。`XY-DESIGN-004 §1.2` 与 `XY-IMPL-013` 写的是删除清理，最新原型已改口为“移出保留进度缓存”，文档与实现/原型三方口径不一致。 | 先由产品确认唯一口径并落库：**方案 A（对齐最新原型“移出书架”）**：新增书架成员/隐藏语义，移出时只解除书架展示关系，保留 `books` 行、`read_progress`、`bookmarks` 与本地文件关系；重加书架/详情可恢复进度；补“移出→重加/重启/备份”测试；同步 `XY-DESIGN-004`、`XY-IMPL-013`、Toast 与确认文案。**方案 B（保留硬删语义）**：明确修订最新原型说明/文案为删除清进度书签，同时在删除事务内清理该书 `content_cache_entries` 与对应 blob（失败补偿/日志），避免缓存孤儿；补缓存清理测试与缓存统计回归（VS-18/VS-06 维护页计数）。无论哪案，都不得保留当前“原型承诺保留进度 + 实现清进度 + 缓存孤儿”三重不一致。 |
| **GAP-041** | P2 / D+UI（搜索「收起」无效） | `apps/reader-desktop/ui/pages/BookshelfPage.slint:451-466`；`apps/reader-desktop/ui/page_ui.slint:31`；`apps/reader-desktop/src/bindings/bookshelf.rs:98-151,601-612` | 搜索行可见条件为 `(root.search-open || root.query != "") && !root.selection-mode`，但「收起」按钮仅 `root.search-open = false`；当用户输入关键词后点击「收起」，`query` 仍非空，搜索行保持可见且过滤未解除，按钮看起来无响应，也没有清空关键词按钮；导航返回书架时 `ShelfUi.shelf-query` 持久保留，搜索行同样展开。`XY-IMPL-022 §1` 登记顶部保留筛选但未定义无法收起状态。 | 明确收起语义并实现：推荐「收起」同时清空 `query` 并调用 `filter-shelf` 重载完整书架（或把行可见性改为仅 `search-open`，收起时清空/暂存关键词并显示“搜索已收起/有筛选”的可恢复提示）；补 Binder/UI 测试：输入关键词→收起→搜索行隐藏且书架恢复全量；重新打开搜索→若保留关键词则显示结果且可再次清除；宽/窄屏真实 UI 截图。 |
| **GAP-042** | P2 / D+UI（置顶卡可拖拽/落点，触发非法排序） | `apps/reader-desktop/ui/pages/BookshelfPage.slint:164-168,558`；`apps/reader-desktop/src/bindings/bookshelf.rs:917-960`；`crates/xy-reader-app/src/features/bookshelf/feature.rs:383-438`；`p_bookshelf_groups::drag_reorder...`；探针 `host-a/vs12_probe.txt` | `ShelfBookCard` 的 `DragArea.enabled`/`can-drag` 使用页面全局 `root.can-drag`，未排除 `book.pinned`；`DropArea` 也未在置顶书目标上禁用 `can-drop`。当前页面只要求存在一本非置顶书 `root.can-drag=true`，置顶卡即可被拖拽或作为落点，随后 Feature 按规则拒绝并返回 `invalid input: 置顶书籍不可拖拽跨区排序` / `invalid input: 拖拽目标不可为置顶书籍`；Binder `on_shelf_drag_reorder` 用 `format!("排序未生效：{error}")` 原样投影，探针确认英文前缀。`p_bookshelf_groups` 5/0 只验证 Feature 拒绝，未覆盖 UI 禁用。 | UI 按书禁用：`can-drag: root.can-drag && !book.pinned`；`DropArea.can-drop(event) => { return root.can-drag && !book.pinned ? DragAction.move : DragAction.none; }`（或 `enabled` 同理），保证置顶卡既不可拖出也不可作落点；同时 Binder 错误改走 `safe_error_text(&error, "排序失败，请重试")` 并写日志（与 GAP-043 同改）；补 UI 真实交互测试：置顶区不可拖、拖普通书到置顶卡不落库且无错误条。 |
| **GAP-043** | P2 / D+E（书架操作错误文案直出英文前缀/内部 ID/底层细节） | `apps/reader-desktop/src/bindings/bookshelf.rs:12-33,434,575-598,641-668,917-960,1023-1062,1125-1127`；`crates/xy-reader-app/src/features/bookshelf/feature.rs:92-95,383-438`；`crates/xy-reader-app/src/shared/error_text.rs`；探针 `host-a/vs12_probe.txt`；`XY-ENG-001 §7.3` | 探针实测 Feature 原始错误：缺失置顶 `book not found: missing-vs12`、空 ID 删除 `invalid input: 书籍 ID 不能为空`、置顶拖拽 `invalid input: 置顶书籍不可拖拽跨区排序`；Binder `clean_error_text` 只做前缀剥离，缺书时会直接把内部 ID `missing-vs12` 显示到 `shelf-error`；`on_open_book` 写 `format!("打开书籍失败：{error}")`、`on_back_to_shelf` 拼接裸 `{error}`、拖拽 `排序未生效：{error}`、换源继续用 `clean_error_text` 处理 `snapshot.error`；而安全基础设施 `safe_error_text` 当前仅探索页采用。批量删除缺失/重复、分组增改删与信息读取同存在该风险。 | 在 `BookshelfFeature`/Binder 统一使用 `safe_error_text`（动作级中文兜底：置顶失败/删除失败/批量删除失败/分组操作失败/打开书籍失败/排序失败/换源失败），对 `InvalidInput` 中文业务原因保留、对 `BookNotFound/Storage/ChapterNotFound` 等回落固定中文并把原始错误写 stderr/日志；不得在 `shelf-error` 展示 `invalid input:`、`book not found:`、内部 ID、SQL/URL/UUID；补错误文案单测（缺失置顶不得含 `missing-vs12`、空 ID、置顶拖拽、存储失败模拟）；与 GAP-019/024/026/038 同批收口更佳。 |
| **GAP-044** | P2 / D+UI（删除二次确认遮罩点击穿透风险） | `apps/reader-desktop/ui/pages/BookshelfPage.slint:156-180,299-315`；`apps/reader-desktop/src/bindings/bookshelf.rs:556-598` | `ShelfBookCard` 的 `if root.confirming : Rectangle` 覆盖层只有文字与「确认删除/取消」两个 `PaperButton`，覆盖层本身没有 `TouchArea` 拦截指针；在 Slint 中纯 `Rectangle`/`Text` 不消费指针事件，覆盖在卡片空白/文字区域的点击会落到下层 `DragArea`/`TouchArea`，可能触发 `open-book`（打开书籍）或开始拖拽，同时确认态仍保留在卡片，造成误操作。此为静态结论，需主机 B 真实 UI 点选确认框文字/空白区复现。 | 在确认覆盖层最底部加满卡片 `TouchArea { clicked => { root.cancel-delete(); } }`（或只拦截不关闭，视产品确认；至少消费点击并 `mouse-cursor: default`），按钮保持更高层可点击；同时检查 `move-menu-open`/`info-visible` 全屏遮罩是否同样缺少拦截（属 VS-17 范围一并复核）；补真实 UI 回归：确认态点空白/文字不打开书籍、不拖拽，点取消回到原卡片，点确认才删除。 |
| **GAP-045** | P2 / D+UI（空自定义分组仍套用书架空态文案） | `apps/reader-desktop/ui/pages/BookshelfPage.slint:512-539`；最新原型 `ui-prototype-paper-ink-integrated-v1.html:3536-3538`；`bindings/bookshelf.rs:153-229` | 空态仅按 `root.query == ""` 判断，标题 `书架还没有书`、说明 `从发现添加书籍，或通过右上角菜单导入本地文件。`、按钮 `去发现`；当用户位于某个空自定义分组（如「待读」）且无搜索词时，仍显示全局书架空态，误导用户以为书架为空；最新原型明确分组空态为 `这个分组还没有书 / 切换分组，或从右上角菜单导入本地书籍 / 添加分组。`。Binder 已提供 `active-group-label`/`shelf_active_code`，可实现分组判断。 | 空态区分 `query != ""` / 当前分组非全部且 `shelf_active_code != "all"` / 全空三分支：自定义/默认空分组显示与原型一致的“这个分组还没有书”和切换分组/导入引导（可保留“去发现”按钮或按分组回退）；搜索无结果保持“没有匹配的书籍/换一个关键词”；补 Binder/UI 状态投影测试与宽/窄屏截图。 |

## 5. 观察项（OBS）与边界（C）

- **OBS-029（最新原型菜单/管理弹层差异，P3，已登记边界）**：最新整合原型书架菜单为「列表视图、排序：最近阅读、分组管理、书架管理、导入导出、添加本地书籍」（`ui-prototype-paper-ink-integrated-v1.html:2107-2113`），`书架管理` 打开列表弹层（行内置顶/移出）；当前菜单为「分组管理、书架管理（选择模式提示：批量移动/删除）、导入 / URL、书源管理、规则中心」（`BookshelfPage.slint:585-615`），无列表视图/排序/导入导出/本地书直入口，`书架管理` 实际进入选择模式。`XY-IMPL-022 §7` 已登记 M2 布局/排序归 P2 不在 VS-17，`XY-IMPL-046` 保留选择/批量/分组/导入-URL 等；导入导出/本地书分别属 VS-15/VS-13。建议阶段 3/后续 UI 计划统一原型口径并在 `XY-IMPL-022` 补充“当前菜单 vs 原型菜单”映射，不按假闭环判 D；若产品要求严格按最新原型，应另立 UI 增补切片并确认后端能力。
- **OBS-030（书架卡置顶标记重复 + 文档描述滞后，P3）**：`BookshelfPage.slint:258-266` 置顶时作者行追加 `· 已置顶`，同时 `shelf_items_with_query` 的 `subtitle` 前缀又写 `已置顶 · `，封面内也有「置顶」徽标，同一卡片最多出现三次置顶提示；建议去重为封面徽标 + 一处文字。另 `XY-IMPL-022 §1/§6` 仍写“卡片新增信息按钮/完整”，当前 Phase 2 后卡片表面按钮已移除、操作在右键菜单/遮罩，建议在文档同步时补“Phase 2 后交互位置”注记（文档漂移，不记新 GAP）。
- **C 边界（不判 D）**：
  - `XY-IMPL-013` 旧路径 `Core/Data/Platform/Feature/Host/UI` 与旧测试数（当年 51 passed）为历史写法，不因旧路径记缺陷；
  - `XY-IMPL-046` 明确 `ShelfBookItem` 不新增伪造字段（无阅读进度/状态/最新章），最新原型卡片的进度条/状态 pill/更新时间等为后续数据切片或视觉参考，不判 D；
  - `XY-IMPL-022 §7` 明确 M2 布局设置/列表视图/排序/网格列数/封面比例/未读角标不在 VS-17，私密书架/系列/批量下载/导入导出/WebDAV/多端同步范围外；
  - 本地导入/添加 URL 归 VS-13；导入导出/备份归 VS-15/VS-06；分组/选择/拖拽/书籍信息/书架换源归 VS-17（GAP-042/044 属当前书架页可见的跨切片交互，建议随 VS-17 批次收口）；
  - 书架右键菜单「查看详情」→ `on_open_shelf_detail` 用 `routes.replace_all([Shelf, BookDetail])`、返回路径复由 VS-04 已验，不重复判；书架换源候选/切换复用 VS-11 既有用例，其选项/校验等缺口归 VS-11 GAP-035～039，不在本片重复编号；
  - `OBS-003/OBS-004②/GAP-004` 暂停未动，`OBS-005/006/007` 未纳入，`GAP-012` 仍移交 VS-16。

## 6. UI 与原型对照摘要（本片相关）

- 最新整合原型书架（v10 紧凑化，参考 `ui-prototype-paper-ink-integrated-v1.html`）：页头 38px、搜索图标 + 更多菜单；分组 Tabs 下划线式含计数；卡片 `3:4` 封面、圆角 14、卡面 padding 10、标题 14px/作者 10px、高度 `cover+78px`；卡片整卡点击进入阅读，右键/上下文提供管理操作；空态分全空/空分组/无搜索结果；管理弹层说明移出保留本地文件与进度缓存；菜单含视图/排序/导入导出/本地书。
- 当前 `BookshelfPage.slint`（703 行）+ `bindings/bookshelf.rs`（1129 行）已实现 Phase 2 卡片视觉、分组 Tabs、搜索、选择模式/批量操作、分组管理路由、拖拽排序、书籍信息与书架换源；与原型的主要差异集中在**删除/移出语义（GAP-040）、搜索收起（GAP-041）、置顶拖拽/报错（GAP-042）、错误文案安全（GAP-043）、确认遮罩穿透（GAP-044）、分组空态（GAP-045）**，以及已登记边界的菜单/弹层/卡片进度字段（OBS-029/030/C）。
- 本片主机 A 未构建当前基线桌面壳、未取得当前基线真实 UI 截图；以上为当前源码 + 最新整合原型静态对照，最终以主机 B 当前基线 1280×800 / 720×520 真实 UI 复核为准。

## 7. 主机 B 可转发提示词（VS-12 只读复核）

> 状态：主机 B 当前仍不可用，恢复后转发以下提示词即可；不要修改业务代码/UI/schema/依赖。

```text
请基于主机 A 已推送的 `origin/task/vs12-audit-a` 新建独立工作树与分支 `task/vs12-audit-b`（若远端存在同名分支先确认，禁止 force push/改写历史/推 main）。这是 XY-PLAN-017 阶段 2 的 VS-12「书架管理」只读复核任务，禁止修改业务代码、UI、schema、迁移或依赖，只允许在 `docs/test/evidence/ui-backend-audit-20261227/` 下新增 `remote-vs12-b.md` 与 `remote-vs12-b*` 证据文件，并提交推送 `task/vs12-audit-b`。

请先读：`docs/test/evidence/ui-backend-audit-20261227/14_vs12_audit.md`（主机 A 初检报告）、`01_slice_audit_matrix.md`、`02_ui_delta_matrix.md`、`03_gap_register.md`、`04_evidence_index.md`、`docs/plan/XY-PLAN-017*`、`docs/engineering/XY-IMPL-013*`、`XY-IMPL-022*`、`XY-IMPL-046*`、`docs/design/XY-DESIGN-004 §1.2`、`XY-DESIGN-005`、`XY-DESIGN-006`、`XY-ARCH-005/007/008/009`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3` 与最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` 的书架段落（约 2100-2145 / 3237 / 3519-3645 及 v10 样式）。遵守只读排查：不改业务代码/UI/schema/依赖/迁移，不碰 OBS-003/OBS-004②/GAP-004 暂停项与 GAP-012（已移交 VS-16）；当前书架页含 VS-17/Phase2 增量，按报告 §1/§5 口径区分归属，不把已登记边界当新 D，但真实可见问题应如实复核。

复核目标：
1. 静态核对当前基线 `book.rs`、`delete_shelf_book.rs`、`set_book_pinned.rs`、`reorder_shelf_books.rs`、`batch_delete_books.rs`、`features/bookshelf/feature.rs`、`book_store.rs`、`book_group_store.rs`、`book_repository.rs`、`bindings/bookshelf.rs`、`app.slint`、`page_ui.slint`、`BookshelfPage.slint`、`navigation.rs`/`window.rs`/`restore.rs`，确认主机 A 的排序/置顶/删除/分组/编辑态五层链路、行号与“当前原型 vs 实现边界”口径。
2. 在当前基线构建的桌面壳真实 UI（1280×800 宽屏与 720×520 窄屏）中复核：
   - 主链路：多本书书架展示（封面 3:4/卡宽/两列或三列不溢出）、分组 Tabs 计数与切换、书名/作者来源搜索与清空、空书架/空分组/搜索无结果三态；打开书籍进入阅读并返回；右键/菜单置顶→顺序置顶最前→再置顶顺序→取消恢复并重启保持；删除两步确认→确认删除→级联清理→重查无索引错位；批量选择移动/删除与分组管理入口（记录为 VS-17 叠加回归，不重复判 VS-17 全量）；
   - GAP-040：核对最新原型“移出书架不会删除本地文件或阅读进度缓存”与当前硬删确认/Toast/DB 的冲突；隔离数据目录准备有进度/书签/章节缓存的书→删除→查 `content_cache_entries`/blob/`read_progress`/`bookmarks`/`local_book_files` 与本地文件是否仍在，记录前后计数与截图/DB 快照（不改生产代码）；
   - GAP-041：输入关键词显示过滤结果→点「收起」→确认搜索行是否仍可见/是否无响应、导航返回后是否仍展开；记录宽/窄屏截图；
   - GAP-042：准备至少 3 本书并置顶 1 本→尝试拖拽置顶卡到普通书、拖普通书到置顶卡→观察是否出现错误条、是否含 `invalid input:`，并核对 UI 是否应直接禁用置顶拖拽/落点；
   - GAP-043：用隔离 DB/真实 UI 触发缺失书籍置顶/删除、空 ID/排序失败等可触发路径（无法自然触发则用只读探针/源码说明），确认 `shelf-error` 是否显示 `invalid input:`/`book not found:`/内部 ID；检查打开书籍失败/返回书架保存/换源失败路径是否裸 `{error}`；
   - GAP-044：右键删除进入确认遮罩→点击遮罩文字/空白区（不要点按钮）→确认是否穿透打开书籍或开始拖拽；再点取消/确认分别验证；同时顺带记录移动分组/书籍信息/换源遮罩是否能点穿（VS-17 观察）；
   - GAP-045：新建空自定义分组（如「待读」）→切到该分组→确认空态标题/说明是否仍为“书架还没有书/从发现添加书籍…”而非“这个分组还没有书”；再测搜索无结果文案；
   - OBS-029/030/C：核对最新原型菜单（列表视图/排序/导入导出/添加本地书籍）与当前菜单差异、书架管理进入选择模式而非管理弹层、卡片置顶标记重复、卡片是否缺进度/状态字段（确认是否与 `XY-IMPL-022 §7`/`XY-IMPL-046 §2` 登记边界一致）；不把导入导出/本地书/布局排序边界直接判 D，只记录原型差异与真实入口表现。
3. 复跑定向验证（4 GiB/单线程约束可用 `--offline -j 1`，记录真实数字）：`cargo test -p xy-reader-app --test k_bookshelf_management --offline -j 1`、`cargo test -p xy-reader-app --test p_bookshelf_groups --offline -j 1`、`cargo test -p xy-reader-app --lib --offline -j 1`、`python3 tools/ui_gate.py`、`python3 tools/engine_gate.py`、`cargo fmt --check`（必要时在桌面壳目录追加同命令）；受限未执行项如实写明，不得把旧构建截图当当前基线证据。
4. 若发现新问题按 GAP-046+ / OBS-031+ 续编号，并同步更新报告、01/02/03/04（仅新增/更新 VS-12 复核结论，不改写主机 A 证据）；交付 `remote-vs12-b.md` 含：环境与时间、构建/启动方式、测试真实结果表、每条 GAP/OBS 的验证结论（确认/否定/需补充）、真实 UI 截图清单与观察、新增问题、受限未执行项、提交哈希与推送分支。完成后把分支与证据路径回报给用户/主机 A。
```

## 8. 本轮文档同步

- 新增：`14_vs12_audit.md`、`host-a/vs12_probe.txt`、`vs12_tests.txt`、`vs12_format_and_gates.txt`。
- 同步：`01_slice_audit_matrix.md`（标题、状态行、VS-12 行、§3.11、§4、§15）、`02_ui_delta_matrix.md`（标题、状态、§1.10、§3、§16）、`03_gap_register.md`（GAP-040～045、OBS-029～030、优先级建议）、`04_evidence_index.md`（§21）、`docs/plan/XY-PLAN-017*`（切片表、状态/适用基线、§8.8、changelog）、`README.md`、`00-项目文档总索引.md`（v5.05）、`docs/guide/XY-OVERVIEW-001*`（补记 26）。
- 未改：生产代码、UI、迁移/schema、依赖、`Cargo.lock`。

## 9. 单轨轻量复核（2026-12-28，当前审计链 `task/stage3-audit-a @ 784de40`）

- 背景：按 `XY-PLAN-017 §6` 单轨策略，不再等待 `task/vs12-audit-b` 双轨复核；当前 4 GiB 主机在最新审计链做静态/源码/轻量自动化复核，真实 UI 与桌面壳/根全量进待大内存集中补证清单。
- 基线/范围：`task/stage3-audit-a @ 784de40`；仅改审计文档/证据，不改业务代码/UI/schema/依赖。核对 `XY-IMPL-013`、叠加 `XY-IMPL-022`/`XY-IMPL-046`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006`、`XY-ARCH-005/007/008/009`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3` 与最新整合原型书架段落。
- 轻量自动化（日志 `host-a/vs12_single_tests.txt`）：`k_bookshelf_management` **2/0**；`p_bookshelf_groups` **5/0**；`xy-reader-app --lib` **30/0**（均 0 failed / 0 ignored）。
- 门禁/静态（日志 `host-a/vs12_single_fmt_gates.txt`）：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（0001～0011，无 0012+）。
- 当前源码复核（日志 `host-a/vs12_single_source_checks.txt`）：
  - **GAP-040 仍存在**：`DeleteShelfBook::execute` 仍直接 `delete_book` 硬删；`bindings/bookshelf.rs:578-585` 仍提示「已从书架删除该书，相关进度与书签已清理」；`book_store.rs`/`delete_shelf_book.rs` 无 `content_cache_entries` 清理；最新原型仍含「移出书架不会删除本地文件或阅读进度缓存」，硬删+缓存孤儿与原型口径冲突未解。
  - **GAP-041 仍存在**：`BookshelfPage.slint:454-464` 搜索行可见性仍 `(search-open || query != "") && !selection-mode`，但「收起」仍只 `search-open = false`、不清空 `query`，query 非空时仍无法收起。
  - **GAP-042 仍存在**：`BookshelfPage.slint:164-171` `DropArea`/`DragArea` 仍只看 `root.can-drag`，未排除 `book.pinned`；页面绑定（`:554-558`）仍 `can-drag: root.can-drag && !root.selection-mode`；置顶卡仍可拖拽/作落点并触发 `invalid input:` 错误。
  - **GAP-043 仍存在**：`bindings/bookshelf.rs` 仍仅 `clean_error_text` 剥前缀，缺书/内部 ID 仍可显示；`:434`「打开书籍失败：{error}」、`:479/483`「保存阅读进度失败：{error}」/「结束阅读会话失败：{error}」、`:954`「排序未生效：{error}」、`:1060` 换源仍 `clean_error_text`；`safe_error_text` 未用于书架路径。
  - **GAP-044 仍存在**：删除确认覆盖层（`BookshelfPage.slint:299-316`）仍只有 Rectangle+文字+两按钮，无底层满卡 `TouchArea` 拦截，覆盖层空白/文字点击仍可能穿透到卡片 `TouchArea`/`DragArea`。
  - **GAP-045 仍存在**：空态（`BookshelfPage.slint:514-538`）仍仅按 `query == ""` 显示「书架还没有书/从发现添加书籍…/去发现」，未区分空自定义分组；最新原型仍含「这个分组还没有书」，未套用分组空态。
  - **OBS-029/030 仍存在**：菜单（`:585-620`）仍为分组管理/书架管理/导入-URL/书源管理/规则中心，无原型列表视图/排序/导入导出/添加本地书籍；书架管理仍进选择模式；置顶提示仍多处重复（封面徽标 + `author · 已置顶` + `subtitle` 前缀 `已置顶 ·`）。
- 结论：无新增 GAP/OBS，后续新编号仍自 **GAP-085 / OBS-052** 起；GAP-040～045 与 OBS-029/030 状态不变（待用户确认修复批次）；**VS-12 单轨轻量复核完成，暂不判 A**，真实 UI 待大内存集中补证。
- 待大内存补证清单（VS-12）：桌面壳构建/测试、根全量、Xvfb+openbox 1280×800/960×700/720×520 真实 UI——书架多书/分组 Tabs/搜索/空态/置顶顺序/删除确认/批量移动删除与分组管理回归；删除前有进度书签章节缓存→删除后核对 `content_cache_entries`/blob/`read_progress`/`bookmarks`/`local_book_files` 与本地文件；搜索输入关键词点「收起」及返回书架后状态；置顶卡拖拽/作为落点与错误条；缺失书籍置顶/打开失败/排序失败/换源失败文案是否含 `invalid input:`/`book not found:`/内部 ID；删除确认遮罩点文字/空白是否穿透；空自定义分组/搜索无结果文案；最新原型菜单差异与卡片置顶标记重复；宽窄屏/深色/115% 布局与 DB 快照。
