# 18 VS-17 书架分组与编辑态审计（阶段 2，主机 A 只读初检）

- 日期：2026-12-28
- 基线：`task/vs16-audit-a @ 14c1c3c`；分支 `task/vs17-audit-a`；工作树 `/home/user/Doubao/chats/38461405970773506-vs18-audit-a-20261228` 的实际目录为 `...-vs17-audit-a-20261228`。
- 范围：`XY-IMPL-022` VS-17「书架分组与编辑态」（内置虚拟只读「全部」「默认」、自定义分组 CRUD/排序/校验、S17 选择模式与批量移动/删除、拖拽排序与置顶边界、书籍信息只读、书架入口换源、订阅源卡片/行展示的现行口径、路由 S10 与 `window-state.conf` 保存恢复、迁移 `0011_normalize_book_groups.sql`），叠加核对 `XY-IMPL-046` Phase 2 卡片视觉与最新整合原型书架/分组/管理/选择/拖拽/信息/换源及订阅源段落。
- 规范依据：`XY-PLAN-006 v1.1 §4 VS-17`、`XY-PLAN-007 v1.3`、`XY-PLAN-016`、`XY-ARCH-005 v1.2 §2.1/§3/§4.2`、`XY-ARCH-007 v1.2`、`XY-ARCH-008 v1.0 §4.3/§11.1`、`XY-ARCH-009/011 v1.0 §4`、`XY-DESIGN-004 v1.2 §1.2`、`XY-DESIGN-005/006 v1.0 §7`、`XY-SPEC-003 v1.5 §2.12/§2.13`、`XY-SPEC-006/007 v2.1 §4.2/§6/§7`、`XY-ENG-001 §7.3`、`XY-ENG-002`（`ui_gate` 上限 760）、最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html`。
- 约束：只读审计；未修改业务代码/UI/schema/依赖，未改 `main`；未构建当前基线桌面壳真实 UI，真实交互/截图/桌面壳全量测试待主机 B 复核。

## 1. 结论摘要

- **主链路静态/轻量通过**：内置「全部」「默认」不落库、自定义分组新建/重命名/上移下移/删除（不删书、成员级联清、当前筛选回「全部」）、名称 trim/≤12 Unicode 标量/拒绝「全部」「默认」/重名/禁用移动、选择模式批量移动（含移回默认）/批量删除确认、拖拽单事务 `BOOK_PIN_BASE-1-index` 重排、置顶/取消置顶不写 `updated_at`、书籍信息字段与 UTC+8 时间格式、书架换源复用 Host `FindBookSourceCandidates`+`SwitchBookSource` 保 `book_id`/进度/书签、路由 `Route::BookGroups=15` 与 `window-state.conf` 保存恢复、迁移 0011 与 schema v11 均存在真实接线并通过定向测试。
- **暂不判 A**：新增 5 个 P2 缺口（GAP-063～067）与 3 个观察项（OBS-037～039），叠加既有 GAP-040～045 的复核；待主机 B 真实 UI 复核与用户确认修复口径/批次。
- **口径重要发现**：最新整合原型的分组管理是书架内模态且只有添加/删除、删除去向文案「未分组」；当前按 `XY-PLAN-007` 保留独立 S10 页并扩展重命名/排序、内置名「默认」。属于三方文档口径冲突，见 GAP-063，需产品确认统一真源，不在审计阶段擅自改代码。
- **当前基线与 VS-17 记录的另一处漂移**：`XY-IMPL-022`/`XY-PLAN-006`/`XY-DESIGN-006 §7` 记录“订阅源首字图标卡片网格按 list-width 720/480 分 3/2/1 列”，但当前 `SubscriptionSourcesPage.slint` 实际由后续 `XY-IMPL-040`～`052` UI 系列按最新整合原型改回行式源列表（`.sub-source` 行，含首字图标/名称/描述/状态）；不判功能缺失，登记 OBS-037 文档滞后。

## 2. 五层链路复核

| 层 | 位置 | 核对结果 |
|---|---|---|
| UI/路由 | `apps/reader-desktop/ui/pages/BookGroupsPage.slint`、`BookshelfPage.slint`、`SubscriptionSourcesPage.slint`、`ui/page_ui.slint`、`ui/app.slint`（742 行） | S10 `BookGroupsPage` 118 行：标题/返回、说明、新建输入、错误/消息条、分组行（名称/计数/内置/查看/上移/下移/重命名/删除/内联重命名）、`ScrollView height: parent.height - 210px`；书架选择/移动/信息/换源弹层绑定完整；订阅源当前为行式 `SubscriptionSourcePane`（与原型 `.sub-source` 一致） |
| Binder/投影 | `bindings/bookshelf.rs` 1129 行、`confirm.rs`、`restore.rs`、`subscription.rs`、`shell/window.rs`、`navigation.rs`、`form_state.rs` | 分组 CRUD/排序、选择/移动/删除、拖拽、信息、换源、S10 返回、路由恢复与保存均接线；发现 GAP-063～066 |
| Feature/用例 | `features/bookshelf/{feature.rs,state.rs}`、`library/usecases/*`、`host` | 14 个用例真实调用；选择集与过滤、摘要刷新失败回退、拖拽边界、批量移动/删除；发现 GAP-066/067 与观察 OBS-039 |
| 模型/端口 | `BookGroupSummary`、`ShelfBookInfo`、`BookGroupRepository`、`BookRepository`、`validate_group_name`（`group_name.rs`：trim 非空、Unicode 标量 ≤12、保留名「全部/默认」拒绝、重名拒绝） | 语义与 `XY-SPEC-003 §2.12/§2.13` 一致；虚拟内置不落库 |
| Store/迁移 | `book_group_store.rs`、`book_store.rs`、`book_group_repository.rs`、`0011_normalize_book_groups.sql`、schema v11 | 事务建/改/删/移动/批量/重排；0011 改非法/保留历史行名；探针确认遗留真实内置行边界见 GAP-067 |

## 3. 轻量测试与探针

- `cargo test -p xy-reader-app --test p_bookshelf_groups --offline -j 1`：**5 passed / 0 failed**（1.43s）。
- `cargo test -p xy-reader-app --test k_bookshelf_management --offline -j 1`：**2 passed / 0 failed**（1.01s）。
- `cargo test -p xy-reader-app --lib --offline -j 1`：**30 passed / 0 failed**。
- 临时只读探针 `crates/xy-reader-store/tests/vs17_probe.rs`（运行后已删除，不入库）：**1 passed / 0 failed**（0.08s），在临时 SQLite 手工套 `0001`～`0010` 后写入遗留真实内置行（`is_builtin=1, group_code='all'/'default', name='全部'/' 默认 '`）与一条用户分组、一本挂 `legacy-all` 的书籍，再以 `SqliteReaderStore::open` 跑 0011 迁移：
  - `summary id=None code=Some("all") name=全部 builtin=true count=1`
  - `summary id=None code=Some("default") name=默认 builtin=true count=0`
  - `summary id=Some("legacy-all") code=Some("all") name=旧分组-legacy-a builtin=true count=1`
  - `summary id=Some("legacy-default") code=Some("default") name=旧分组-legacy-d builtin=true count=0`
  - `summary id=Some("user-read") code=None name=待看 builtin=false count=0`
  - `legacy_all_db_name=旧分组-legacy-a`、`move_to_legacy_builtin_err=Some("invalid data: 不能移动到内置分组")`、`schema_version=11`
- 格式/门禁（探针源码删除后）：根 `cargo fmt --all -- --check` exit 0；桌面 `cargo fmt --manifest-path apps/reader-desktop/Cargo.toml -- --check` exit 0；`ui_gate` `app.slint=742 行；errors=0 warnings=0`；`engine_gate` v1.6 members=15 target_crates=11/11 errors=0 warnings=0。
- 日志：`host-a/vs17_tests.txt`、`host-a/vs17_probe.txt`、`host-a/vs17_format_and_gates.txt`。

## 4. 缺口与观察项

### GAP-063（D+UI+E，P2，待产品口径确认）：分组管理承载形态/删除去向与最新整合原型冲突

- **位置/证据**：最新整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html:3584-3612`（`openShelfGroupModal()` 书架内模态：标题「书架分组」、说明“删除分组后，组内书籍会移入「未分组」，不会从书架移除。”、行仅名称/计数/删除、底部 `maxlength="12"` 新建+「添加分组」+「关闭」，`deleteShelfGroup` 将书移入「未分组」并 toast 共 N 本，删除当前分组回「全部」；名称拒「全部」「在读」）；当前 `apps/reader-desktop/ui/pages/BookGroupsPage.slint` 为独立页 S10（`XY-PLAN-007 v1.3 §2` 明确把分组管理作为二级独立页、`XY-ARCH-008` 路由 15），删除去向为内置虚拟「默认」，新增重命名/上移/下移，描述为“删除分组不会删除书籍”，删除成功消息“已删除分组，书籍已保留在书架”（不显示移动本数）；输入 `LineEdit` 无前端 `maxlength`，只靠后端拒绝超 12 字；`BookGroupsPage.slint:88-100` 每行最多 5 个固定宽操作按钮（720 截图中被挤压到约 42px 宽）。
- **影响**：用户按最新整合原型验收时会看到“模态变独立页、未分组变默认、能力与文案不一致”；原型删除带移出本数提示、当前不提示，且超长名称先输入再由后端报错而不是前端限制。
- **修复方向（未实施）**：先由用户/产品确认唯一真源——保留现行 S10 独立页（则更新最新原型/设计说明与删除文案、补 `maxlength`/计数提示，保留重命名/排序为已确认扩展），或改为书架模态（则同步改 `XY-PLAN-007`/`XY-ARCH-008` 的 S10 登记与路由状态）；确认后再定 UI 批。注意与 VS-12 GAP-040 删除/移出口径、VS-13 GAP-052 独立页/模态族相关但不重复编号。

### GAP-064（D+UI，P2，待 host-b 真实 UI 确认）：移动分组/书籍信息弹层缺遮罩与面板事件拦截，可穿透且点击遮罩不关闭

- **位置/证据**：`apps/reader-desktop/ui/pages/BookshelfPage.slint:609-641`（`if root.move-menu-open : Rectangle`）与 `:643-700`（`if root.info-visible : Rectangle`）外层仅背景 `Rectangle` + 内层面板 `Rectangle`，无全屏 `TouchArea` 拦截也无面板吞事件 `TouchArea`（与 GAP-044 删除确认、GAP-059 发现编辑来源同族；GAP-044 修复建议已要求“顺带核对移动/信息/换源遮罩”，本片确认此两处未接）；`more-open` 有全屏 `TouchArea` 但这两个弹层没有。
- **影响**：点击遮罩空白或面板内空白/文字会穿透触发下层书架卡片打开书籍、复选框/更多按钮、拖拽落点等；点击遮罩不能关闭移动/信息弹层（与已登记弹层交互不一致）。
- **修复方向（未实施）**：两处补全屏 `TouchArea`（点击遮罩关闭/按取消语义）+ 面板内 `TouchArea` 吞事件；`info-visible` 打开时考虑互斥关闭 `more-open`/移动菜单；与 GAP-044/GAP-059 同批，补真实 UI 穿透回归。

### GAP-065（D+UI，P2，源码确认，待 host-b 真实 UI 验证）：移动分组弹层打开时 Esc/返回先退出选择模式且弹层残留

- **位置/证据**：`apps/reader-desktop/src/shell/window.rs:429-438` 路由 0 返回优先序为 `shelf_more_open` → `shelf_selection_mode` → `shelf_info_visible` → `shelf_move_menu_open`；移动菜单只能在选择模式打开，故按 Esc/返回时先命中 `shelf_selection_mode` 调 `invoke_exit_shelf_selection()`；`on_exit_shelf_selection`/`refresh_shelf_view` 不关闭 `shelf_move_menu_open`，弹层仅由 `on_close_shelf_move_menu`/移动成功关闭（`bindings/bookshelf.rs:717-753`）。`on_shelf_move_selected` 错误分支只把错误写到书架页 `shelf_error`（`BookshelfPage.slint:609` 遮罩下，弹层内不可见）。
- **影响**：移动弹层打开时按一次 Esc 选择被退出、弹层仍悬空且 `selected_count=0`；再点目标会走空选择移动报错且错误被遮罩挡住，需要第二次 Esc 才关闭；若此间点击下层卡片还可能穿透（叠加 GAP-064）。
- **修复方向（未实施）**：`navigate_back` 路由 0 把 `shelf_move_menu_open` 提到 `shelf_selection_mode` 之前（并确保与 `shelf_info_visible`/`more_open` 互斥）；`exit_shelf_selection`/`refresh_shelf_view` 在选择模式关闭或已选为 0 时同步关移动菜单并清空；移动错误在弹层内或关闭后全局条显示；补状态/UI 回归。

### GAP-066（D+UI，P2，源码确认）：书架换源成功后信息弹层只刷新“书源”字段，目录数/进度等仍为旧值

- **位置/证据**：`apps/reader-desktop/src/bindings/bookshelf.rs:1097-1117` `on_select_shelf_switch` 成功后调 `load_shelf_book_info(&book_id)`，但仅 `window.set_shelf_info_source(info.source_name.into())`；`BookshelfPage.slint:666-672` 的 `info-title/info-author/info-source/info-chapters/info-progress/info-added` 中除来源外全未重绑（`load_shelf_book_info` 已在 Feature 内更新 `shelf_info`，未投影到 UI）；现有证据 `source_switch_1280.png`/`source_switch_after_1280.png` 只覆盖来源名与 toast，未比对目录数；`j_book_switch` 测试证明换源可改章节数（如 2→5）与作者。
- **影响**：同一弹层仍显示旧目录数/进度/作者/加入时间，用户刚看到“已切换至 X（N 章）”但上方“目录：M 章”与之矛盾；关闭重开后才刷新。
- **修复方向（未实施）**：抽出 `apply_shelf_info(window, &ShelfBookInfo)` 统一供打开信息与换源成功后调用（标题/作者/来源/目录/进度/加入时间全字段），重绑 `shelf_info` 失败时给用户可见提示而不是静默保留旧值；host-b 用多章节目标源实测 `info-chapters` 与 toast 一致。

### GAP-067（D+E，P2，探针确认，旧库迁移边界）：0011 只改遗留真实内置行的名称，未归一 `is_builtin/group_code`，导致摘要出现重复只读“影子组”且移动选项选中被拒

- **位置/证据**：`crates/xy-reader-store/src/database/migrations/0011_normalize_book_groups.sql` 仅按 `trim(name)=...`/保留名/长度/重名把 `name` 改为 `'旧分组-' || substr(id,1,8)`，未改 `is_builtin`/`group_code`；`book_group_store.rs::list_group_summaries` 先追加两个虚拟内置（`id=None, code=all/default`）再无过滤遍历 `book_groups` 表行（历史真实内置行以 `id=Some, is_builtin=true, group_code=Some("all"/"default")` 混入）；`move_books_to_group` 校验 `is_builtin==0` 拒移。探针输出见 §3：`legacy-all/legacy-default` 成为 `旧分组-legacy-a/d` 只读行且 `count=1/0`；`move_to_legacy_builtin_err=Some("invalid data: 不能移动到内置分组")`。`XY-SPEC-007 §4.2` 要求 0011 规范化历史非法/保留行，但现有测试只覆盖 `is_builtin=0` 的非法名行，未覆盖真实内置行。
- **影响**：兼容旧库/导入库中若存在 `is_builtin=1` 或 `group_code='all'/'default'` 的真实行，用户会看到两个“全部”语义的分组（虚拟「全部」+只读“旧分组-…”），书架移动选项可能把它列为目标，选中后报不可见文案；书仍挂在影子组里也无法正常改名/删除。
- **修复方向（未实施）**：在迁移/启动修复或 `list_group_summaries`/`list_book_groups` 中归一——把历史真实内置行降为普通自定义组（`is_builtin=0, group_code=NULL`，保留成员与唯一命名），或在摘要与移动选项中排除并把成员并入「默认/全部」口径；若通过新迁移修复需按 `XY-SPEC-006/007` 变更流程登记（schema v11 冻结优先在存储层读时归一/修复，避免破坏冻结）；补 `is_builtin=1` 与 `group_code='all'/'default'` 迁移测试。

### VS-17 观察项

- **OBS-037（P3，文档漂移，非缺功能）**：`XY-IMPL-022 §...`、`XY-PLAN-006 v1.1`（VS-17 P1 条目）、`XY-DESIGN-006 §7` 仍称订阅源为“首字图标卡片网格，按 list-width ≥720 3 列/≥480 2 列/其余 1 列，预留 18px 滚动条，已在 VS-17 收口”；历史提交 `413ba71` 确有 `list-width` 网格，但后续 `31c9407`（`XY-IMPL-040`～`052` UI 按整合原型改造系列）已将 `SubscriptionSourcesPage.slint` 改回行式 `SubscriptionSourcePane`（首字图标 34px+名称/描述/状态/未读标签，与最新整合原型 `ui-prototype-paper-ink-integrated-v1.html:2205,3929` 的 `.sub-source` 行一致），当前 `SubscriptionSourcesPage.slint` 与 `SubscriptionPanels.slint` 无 `list-width`/网格。建议在 `XY-IMPL-022` 加“已被后续 UI 系列覆盖”注记并同步 `XY-DESIGN-006 §7`/`XY-PLAN-006` 行文，清除旧证据引用歧义；不按缺功能判 D。
- **OBS-038（P3，UI 卫生/可读性，待 host-b）**：`BookGroupsPage.slint:60,69-70,88-100` 输入框与重命名输入无 `maxlength`（原型 `maxlength="12"`；后端校验安全中文，但前端可输入超长再报错）；`ScrollView height: parent.height - 210px` 在“错误+成功消息”同时出现或错误换行时会挤压/遮挡底部列表（当前 `book_groups_error_720.png` 单行错误未溢出）；720×520 截图 `book_groups_created_720.png` 自定义行 5 个按钮被压到约 42px 宽，低于 44px 触控建议；建议改垂直弹性布局+内部滚动、前端限长、窄屏动作行折行/更多菜单。
- **OBS-039（P3，反馈槽/残留状态）**：`on_filter_shelf`（`bindings/bookshelf.rs`）不清理上一条 `shelf_message`/`shelf_error`，搜索切换后旧反馈残留；`on_cancel_rename_book_group` 只清 `book_groups_error` 不清 `book_groups_message`；Feature `create_group` 在 `refresh_summaries` 失败时先写 `operation_error` 又写成功 `operation_message`（`move_group`/`rename_group` 的刷新失败同理会成功/错误并存）；`reorder_group_ids`/`delete_group` 等刷新失败时也保留旧成功消息（与 GAP-048/056/061 同族）。建议统一单一反馈槽/失败清成功消息，随相关修复批次处理。
- **C 边界**：布局设置（排序/封面色/隐藏未读）M2 P2、私密书架/书系/下载/WebDAV/导入导出/本地书入口不在 VS-17；`XY-IMPL-022 §7` 已登记的旧分组迁移命名不保证去重（本片探针另外发现内置标志未归一，见 GAP-067）、拖拽仅「全部」+非选择态+无筛选、取消置顶回未手动排序区、信息加入时间固定 UTC+8、换源 UI 候选为夹具、未读数未做等边界继续按 C；VS-12 GAP-041/042/043/044/045 与 GAP-040 保持原编号，本片不重复；真实桌面 UI/Windows/Android/真实多源换源未执行。

## 5. UI 增量矩阵摘要

| 改造项 | UI 页面/控件 | 后端/用例 | 判定 |
|---|---|---|---|
| S10 分组管理页/新建/重命名/排序/删除 | `BookGroupsPage.slint` | `Create/Rename/Reorder/DeleteBookGroup` + `list_group_summaries` | 真实接线；与最新原型模态/文案冲突见 GAP-063；布局卫生 OBS-038 |
| 书架分组 chips/当前分组/失效回退 | `BookshelfPage.slint` `group_chips` | `ListBookGroupSummaries`/`LoadBookGroupBooks`/`window-state.conf shelf_group_code` | 通过；旧库影子内置见 GAP-067 |
| S17 选择模式/批量移动/批量删除 | `BookshelfPage.slint` 选择顶栏/复选框/`move-menu` | `MoveBooksToGroup`/`BatchDeleteBooks`/`ConfirmDialog` | 主链路通过；移动弹层拦截/返回序见 GAP-064/065，错误反馈见 OBS-039 |
| 拖拽排序/置顶/取消置顶 | 卡片拖拽柄/落点 | `ReorderShelfBooks`/`SetBookPinned` | 主链路通过；置顶卡拖拽/错误文案沿 GAP-042/043，不重复 |
| 书籍信息模态/单书换源 | `BookshelfPage.slint` info/switch 区 | `LoadShelfBookInfo`/`Host shelf_book_switch_*` | 信息展示/换源事务通过；弹层拦截 GAP-064、换源后字段不刷新 GAP-066 |
| 订阅源卡片/行与分档 | `SubscriptionSourcesPage.slint`/`SubscriptionPanels.slint` | 订阅源列表/打开资源 | 当前行式与最新原型一致；VS-17 记录网格已由后续 UI 系列覆盖，OBS-037 |

## 6. 主机分工与资源估算

- 主机 A（2 vCPU/3.9 GiB/无 swap）：已完成只读初检/定向测试/探针/门禁/文档，未构建当前基线桌面真实 UI；若修 GAP-065/066/067，主机 A 宜承担 Binder/Feature/Store 小改+定向测试（预计 0.5～1.5 小时，内存峰值 <2 GiB）。
- 主机 B（5 vCPU/8.2 GiB，仍不可用/待恢复）：先按既有队列执行 VS-05～VS-13、VS-15、VS-16 只读复核，再基于 `origin/task/vs17-audit-a` 建 `task/vs17-audit-b` 复核本片；真实 UI 构建单任务峰值约 3.0～3.9 GiB/20～40 分钟（视缓存），8.2 GiB 足够，禁止并行多桌面构建；GAP-064/065 需真实点击/键盘验证，GAP-066 需多章节目标源换源验证，GAP-067 用临时 SQLite 旧库迁移复验。
- 修复批次待用户确认：GAP-067（迁移兼容）与 GAP-066（信息字段）建议优先小批；GAP-064/065 与 GAP-044/059 遮罩/状态族合并；GAP-063 先定口径再动代码。

## 7. 主机 B 复核提示词（可直接转发）

```
你在另一台主机复核星阅项目 XY-PLAN-017 阶段 2 的 VS-17「书架分组与编辑态」只读审计。仓库 origin：git@gitee.com:liangjiahe-gitee/xingyue-review.git，先 fetch，基于 origin/task/vs17-audit-a 新建工作树与分支 task/vs17-audit-b（不要改 main，不要 force，不重写历史；只新增 docs/test/evidence/ui-backend-audit-20261227/remote-vs17-b* 证据，不改业务代码/UI/schema/依赖）。若 VS-05～VS-13、VS-15、VS-16 的 host-b 队列尚未完成，按任务顺序先完成它们再执行本片。

先完整阅读：docs/test/evidence/ui-backend-audit-20261227/18_vs17_audit.md（含 GAP-063～067、OBS-037～039）、14_vs12_audit.md、17_vs16_audit.md、03_gap_register.md 中 VS-12/VS-17 段，以及 XY-IMPL-022、XY-PLAN-007、XY-DESIGN-006、XY-DESIGN-005、XY-ARCH-008/XY-ARCH-007、XY-ENG-001/002、最新整合原型 docs/design/ui-prototype-paper-ink-integrated-v1.html 书架/分组管理/选择模式/书籍信息/换源段落。遵守架构文档、UI 架构文档、其他文档规范与最新整合原型；只读复核，不修代码。

任务：
1. 轻量测试与门禁：cargo test -p xy-reader-app --test p_bookshelf_groups --offline -j 1、k_bookshelf_management、xy-reader-app --lib；根/桌面壳 cargo fmt --check；python3 tools/ui_gate.py、python3 tools/engine_gate.py；报告真实结果，失败不掩盖。
2. 真实 UI（1280×800 与 720×520，当前基线桌面壳，不要用旧构建截图）：覆盖书架分组 chips、S10 分组管理（新建含超长/保留名/重名/取消、重命名、上移下移边界、删除当前组确认→回「全部」且书保留在「默认」、返回书架）、选择模式（已选 N/全选/取消/Esc、批量移动含移回默认、批量删除确认）、拖拽（仅「全部」+非筛选，置顶卡与落点）、书籍信息（各字段/关闭/重开）、书架信息内换源（候选/失败/成功后核对来源与目录数/进度/作者是否同步）、重启/路由恢复（S10/shelf_group_code、失效分组回退）。
3. 重点复核缺口：
   - GAP-064：移动分组/书籍信息弹层点遮罩空白/面板空白是否穿透到下层卡片/更多/复选框；点遮罩是否关闭；与 GAP-044/059 同族。
   - GAP-065：移动弹层打开按 Esc/返回是否先退出选择而弹层残留、再点目标是否报错且错误被遮罩挡；双击/穿透风险。
   - GAP-066：换源成功后信息弹层目录数/进度/作者/加入时间是否仍为旧值（用章节数不同的目标源夹具复现）。
   - GAP-063：对照最新整合原型记录当前 S10 独立页/重命名排序/「默认」vs 原型模态/「未分组」/删除本数 toast/输入 maxlength 与窄屏 5 按钮挤压；这是口径待确认项，记录是否影响主链路并给建议，不按缺陷直接要求改代码。
   - GAP-067：用临时 SQLite 构造 v10 库并写入 is_builtin=1、group_code=all/default、name=全部/默认 的真实行，再升级确认摘要重复只读影子组、移动目标被拒；另确认普通 is_builtin=0 非法名迁移正常。
   - 既有 GAP-040～045/042/043/044/045 顺带确认仍未修复（不重复编号）；OBS-037（订阅源行式列表与文档网格描述漂移）、OBS-038（BookGroupsPage 固定高度/无 maxlength/按钮挤压）、OBS-039（旧消息残留）按实际记录。
4. 新增发现按 GAP-068 起/OBS-040 起编号（先读 03_gap_register.md 确认当前最大编号）；证据写入 docs/test/evidence/ui-backend-audit-20261227/remote-vs17-b.md 与截图/日志（remote-vs17-b*），报告主链路是否通过、缺口复现/未复现结论、新增缺口、未执行项与环境限制。不要修改 main，不推送 main，只推送 task/vs17-audit-b；完成后回传分支/提交、证据路径、结论与待用户决定事项。
```

## 8. 文档同步清单（本片仅审计文档）

- 新增：`18_vs17_audit.md`、`host-a/vs17_{tests,probe,format_and_gates}.txt`。
- 同步：`01_slice_audit_matrix.md`（VS-17 状态/§3.15/§19）、`02_ui_delta_matrix.md`（§1.14/§20）、`03_gap_register.md`（标题/顶部状态/GAP-012 之后 VS-17 段/OBS-037～039）、`04_evidence_index.md`（§25）、`docs/plan/XY-PLAN-017_*`（状态/适用基线/切片表/§8.12/changelog）、`README.md`、`00-项目文档总索引.md`（v5.09）、`docs/guide/XY-OVERVIEW-001_*`（补记 30）。

## 9. 单轨轻量复核（2026-12-28，当前审计链 `task/stage3-audit-a @ 8c9b915`）

- 背景：按 `XY-PLAN-017 §6` 单轨策略，不再等待 `task/vs17-audit-b`；当前 4 GiB 主机在最新审计链完成静态/源码/轻量自动化复核，真实 UI/桌面壳/根全量列入待大内存集中补证清单。
- 基线/范围：`task/stage3-audit-a @ 8c9b915`；只读审计，不改业务代码/UI/schema/依赖。核对 `XY-IMPL-022/046`、`XY-PLAN-006/007/016`、`XY-ARCH-005/007/008/009/011`、`XY-DESIGN-004 §1.2`、`XY-DESIGN-005/006 §7`、`XY-SPEC-003/006/007`、`XY-ENG-001 §7.3/002` 与最新整合原型书架/分组/选择/拖拽/信息/换源/订阅源段落。
- 轻量自动化（日志 `host-a/vs17_single_tests.txt`）：`p_bookshelf_groups` **5/0**（2.24s）、`k_bookshelf_management` **2/0**（1.12s）、`xy-reader-app --lib` **30/0**。
- 门禁/静态（日志 `host-a/vs17_single_fmt_gates.txt`）：根/桌面壳 fmt exit 0；`ui_gate` `app.slint=742` 0/0；`engine_gate` v1.6 0/0；schema v11（0001～0011，无 0012+）。
- 当前源码复核（日志 `host-a/vs17_single_source_checks.txt`）：
  - **GAP-063 仍存在**：`BookGroupsPage.slint` 仍为独立 S10 页（`Route::BookGroups`），标题「分组管理」、ScrollView `height: parent.height - 210px`、输入/重命名 `LineEdit` 无 `maxlength`；与最新整合原型「书架内模态 / 未分组 / 删除本数 toast / maxlength=12」及删除后保留文案冲突仍在，待用户/产品确认真源。
  - **GAP-064 仍存在**：`BookshelfPage.slint:609-641` 移动分组、`:643-700` 书籍信息弹层仍只有背景 `Rectangle` 与内层面板，无全屏遮罩 `TouchArea`、无面板吞事件拦截；点遮罩不能关闭、可穿透风险仍在（与 GAP-044/059 同族）。
  - **GAP-065 仍存在**：`window.rs:429-438` 路由 0 返回优先序仍为 `shelf_more_open → shelf_selection_mode → shelf_info_visible → shelf_move_menu_open`；移动弹层仅在 `bindings/bookshelf.rs:712/719/743` 打开/关闭，退出选择/刷新书架不清移动菜单；错误仍只写遮罩下的 `shelf_error`。
  - **GAP-066 仍存在**：`on_select_shelf_switch` 成功分支仍只 `window.set_shelf_info_source(info.source_name)`，未重绑标题/作者/目录数/进度/加入时间；`BookshelfPage.slint:666-672` 其余字段仍取旧 `shelf_info_*`。
  - **GAP-067 仍存在**：`0011_normalize_book_groups.sql` 仍只 `UPDATE name`，未归一 `is_builtin/group_code`；`database/stores/book_group_store.rs:39-85` 先追加虚拟「全部/默认」再无过滤查全表，历史真实内置行仍作为只读影子组混入；`:226-242` 移动仍拒绝 `is_builtin != 0`。
  - **OBS-037 仍存在**：`SubscriptionSourcesPage.slint` 仍 import/使用行式 `SubscriptionSourcePane`（:5/:70），无 `list-width`/网格；`XY-IMPL-022`/`XY-PLAN-006`/`XY-DESIGN-006 §7` 旧网格描述漂移仍在。
  - **OBS-038 仍存在**：`BookGroupsPage.slint:60,104` LineEdit 无 `maxlength`，`:70` 固定 `parent.height - 210px`；错误+成功并存/窄屏 5 按钮挤压风险仍在（待真实 UI）。
  - **OBS-039 仍存在**：`on_filter_shelf`（`bindings/bookshelf.rs:602-608`）不清理旧 `shelf_message`/`shelf_error`；`on_cancel_rename_book_group`（:855-864）只清 `book_groups_error`，保留 `book_groups_message`；Feature 刷新失败时成功/错误并存模式未改。
- 结论：无新增 GAP/OBS，后续新编号仍自 **GAP-085 / OBS-052** 起；GAP-063～067 与 OBS-037～039 状态不变（待用户确认修复批次/口径）；既有 GAP-040～045 结论沿用 VS-12 单轨复核、本片未动；**VS-17 单轨轻量复核完成，暂不判 A**，真实 UI 待大内存集中补证。
- 待大内存补证清单（VS-17）：桌面壳构建/测试、根全量、Xvfb+openbox 1280×800/960×700/720×520 真实 UI——书架分组 chips 与当前分组、S10 分组管理新建（合法/超长/保留名/重名/取消）、重命名、上移下移边界、删除当前组确认→回「全部」且书保留「默认」、返回书架与重启/路由恢复（S10、`shelf_group_code`、失效分组回退）、选择模式（已选 N/全选/取消/Esc、批量移动含移回默认、批量删除确认）、拖拽仅「全部」非筛选、置顶卡拖拽/落点、书籍信息各字段/关闭/重开、信息内换源候选/失败/成功后目录数/进度/作者/加入时间与 toast 一致性；重点验证 GAP-064 点遮罩/面板空白穿透与点击遮罩关闭、GAP-065 移动弹层 Esc 优先关闭与错误可见、GAP-066 多章节目标源换源后全字段刷新、GAP-067 旧库迁移影子组/移动被拒、GAP-063 原型差异/窄屏按钮挤压、OBS-038/039；宽窄屏/深色/115% 与 DB 快照。
