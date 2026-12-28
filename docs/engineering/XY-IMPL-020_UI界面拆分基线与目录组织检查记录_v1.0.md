# XY-IMPL-020：UI 界面拆分基线与目录组织检查记录 v1.0

| 项目 | 内容 |
|---|---|
| 日期 | 2026-12-24 |
| 依据 | `XY-ARCH-007 v1.2 §2.6/§5`、`XY-ARCH-008 v1.0 §5/§9/§11`、`XY-DESIGN-005 v1.0 §1`、`XY-DESIGN-006 v1.0 §7`、`XY-PLAN-006 v1.1` R-2；`XY-DESIGN-003 v0.4` 仅作目标页面地图参考 |
| 范围 | `apps/reader-slice`（新基线唯一 UI 壳） |
| 状态 | 基线检查完成；R-2a～R-2e 已实施并记录（§6–§10） |
| 结论 | 两个大文件必须拆分：`src/main.rs`（2373 行）与 `ui/app.slint`（1849 行）；按“分层 + 业务域 Feature”组织目录，按 `XY-ARCH-007/008` 分批迁移并同步重做界面，不按 VS 编号建目录；批次顺序以 `XY-ARCH-008 §11` 为准（先骨架 + 书架页，再纸墨阅读页） |

## 1. 现状检查

### 1.1 文件规模

| 文件 | 当前规模 | 问题 |
|---|---:|---|
| `apps/reader-slice/src/main.rs` | 2373 行 | 启动、Host 装配、全部页面回调（89 个 `window.on_*`）、窗口状态刷新、维护与导入逻辑混在一起 |
| `apps/reader-slice/ui/app.slint` | 1849 行 | 单一 `ReaderSliceWindow` 内堆 14 个界面状态，用 `in-reader` 等 13 个布尔值切换整棵页面树 |
| `apps/reader-slice/src/app_state.rs` | 19 行 | 只有 Host 与页面选择缓存，尚无导航/布局/浮层状态入口 |
| `apps/reader-slice/src/bindings/*.rs` | 13 个文件 | 已有按 Feature 命名的投影文件，但主要做快照映射，页面 callback 仍集中在 `main.rs` |
| `apps/reader-slice/src/{navigation.rs,layout.rs,shell/}` | 不存在 | 与 `XY-ARCH-008` 目标结构不一致 |
| `apps/reader-slice/ui/{theme.slint,pages/,components/}` | 不存在 | 与 `XY-ARCH-007 §2.6` 目标结构不一致 |

### 1.2 与文档基线的差异

1. 路由：`app.slint` 用 13 个布尔值加默认书架根节点表达页面，不是 `Route + RouteStack + RouteHost`；`in-reader` 还是 `in property`，其余多为 `in-out property`。
2. 回调：89 个回调全部注册在 `main.rs`，未按业务域迁入 `bindings/<feature>.rs`。
3. 目录：缺少 `navigation.rs`、`layout.rs`、`shell/`、`theme.slint`、`pages/`；`app.slint` 同时承担页面、主题色和根壳职责。
4. 标题与注释：`main.rs` 文件头仍写“VS-01 阅读续读”，窗口标题写着“VS-05 订阅阅读”，已落后于 VS-01～VS-15 的现状，迁移时一并清理。
5. 过期设计口径：`XY-DESIGN-003` 已改为“目标页面地图/仅参考”，历史原型作废；新基线 UI 依据为 `XY-ARCH-008` + `XY-DESIGN-005/006`。

### 1.3 迁移性质：不是原样平移

当前 `apps/reader-slice` 的界面是 VS-01～VS-15 阶段用于验证业务链路的开发壳，不是按当前新基线 UI 规范完成的成品：

- 可复用：共享 Feature 的业务状态机、Host/Feature 命令与错误语义、Binder 的快照投影方式、已验证的业务流程；
- 必须重做：窗口与断点、路由/返回栈、主题 Token、页面视觉与交互；阅读页按 `XY-DESIGN-006` 重做，其余页面按 `XY-ARCH-008` + `XY-DESIGN-005` + 目标页面地图与纸墨/MD3 Token 重做，不照搬旧版 `app.slint` 的线性表单式界面；
- 旧 MD3 原型与 `XY-DESIGN-003` 只能用于页面编号地图参考，不能作为新 UI 的视觉依据；
- 后续每批迁移的验收包含“页面按当前设计文档完成视觉/交互”，而不只是“文件拆小且能编译”。

### 1.4 当前页面与回调映射

| 当前 `app.slint` 条件 | 目标页面文件 | 主要 Binder |
|---|---|---|
| 全部布尔值为 false（根书架） | `ui/pages/BookshelfPage.slint` | `bindings/bookshelf.rs` |
| `in-reader` | `ui/pages/ReaderPage.slint` | `bindings/reader.rs` + `settings.rs` + `bookmark.rs` + `book_switch.rs` |
| `in-import` | `ui/pages/ImportPage.slint` | `bindings/import_book.rs` |
| `in-search && !in-detail` | `ui/pages/SearchPage.slint` | `bindings/search.rs` |
| `in-detail` | `ui/pages/BookDetailPage.slint` | `bindings/book_detail.rs` |
| `in-subscription` | `ui/pages/SubscriptionSourcesPage.slint` | `bindings/subscription.rs` |
| `in-subscription-articles` | `ui/pages/SubscriptionArticlesPage.slint` | `bindings/subscription.rs` |
| `in-subscription-reader` | `ui/pages/SubscriptionReaderPage.slint` | `bindings/subscription.rs` |
| `in-bookmarks` | `ui/pages/BookmarksPage.slint` | `bindings/bookmark.rs` |
| `in-rules` | `ui/pages/RulePage.slint` | `bindings/rule.rs` |
| `in-home` | `ui/pages/HomePage.slint` | `bindings/home.rs` |
| `in-maintenance` | `ui/pages/MaintenancePage.slint` | `bindings/maintenance.rs` |
| `in-sources` | `ui/pages/SourcePage.slint` | `bindings/source.rs` |
| `in-book-switch` | 不建独立页面；作为阅读页中的换源底部弹层/浮层路由 | `bindings/book_switch.rs` + `bindings/reader.rs` |

> 换源按 `XY-DESIGN-006` 是阅读页底部弹层，不是独立全屏页面；需要独立文件时可抽为 `ui/components/BookSwitchSheet.slint`（仅在确认复用或页面过大时），不建 `BookSwitchPage.slint` 与 `in-book-switch` 页面级布尔值。

## 2. 目标目录结构

```text
apps/reader-slice/
├── src/
│   ├── main.rs                 # 入口：data_dir、Host 装配、启动 shell、注册 bindings
│   ├── app_state.rs            # Host、页面选择缓存、RouteStack/LayoutClass/Overlay 句柄
│   ├── navigation.rs           # Route、RouteStack（push/replace/back/pop）、页面 ID 映射
│   ├── layout.rs               # LayoutClass 计算、窗口默认/最小尺寸常量、阅读正文最大宽度
│   ├── shell/
│   │   ├── mod.rs              # Shell 装配与 run()
│   │   ├── window.rs           # 窗口创建、生命周期、尺寸/最大化、快捷键、关窗保存
│   │   └── overlay.rs          # 全局 Dialog/BottomSheet/Snackbar 栈、Esc/遮罩关闭顺序
│   ├── bindings/
│   │   ├── mod.rs
│   │   ├── bookshelf.rs
│   │   ├── search.rs
│   │   ├── book_detail.rs
│   │   ├── source.rs
│   │   ├── subscription.rs
│   │   ├── reader.rs
│   │   ├── bookmark.rs
│   │   ├── settings.rs
│   │   ├── book_switch.rs
│   │   ├── home.rs
│   │   ├── rule.rs
│   │   ├── maintenance.rs
│   │   └── import_book.rs      # 对齐 Feature 名 import_book，不写 import.rs
│   └── fixtures/
│       ├── mod.rs
│       └── sample_source.rs
└── ui/
    ├── app.slint               # 根窗口：Theme + RouteHost(route) + 全局浮层；不写页面业务
    ├── theme.slint             # 纸墨/MD3 Token：颜色、字号、间距、圆角、层级；无业务
    ├── pages/
    │   ├── BookshelfPage.slint
    │   ├── SearchPage.slint
    │   ├── BookDetailPage.slint
    │   ├── SourcePage.slint
    │   ├── SubscriptionSourcesPage.slint
    │   ├── SubscriptionArticlesPage.slint
    │   ├── SubscriptionReaderPage.slint
    │   ├── ReaderPage.slint
    │   ├── HomePage.slint
    │   ├── BookmarksPage.slint
    │   ├── RulePage.slint
    │   ├── MaintenancePage.slint
    │   └── ImportPage.slint
    └── components/             # 仅在确有跨页面复用时创建；不预建空壳
        ├── BottomSheet.slint
        ├── ListItem.slint
        ├── EmptyState.slint
        └── ...
```

说明：

- 页面私有子视图（例如阅读页的目录抽屉、三点菜单、阅读设置抽屉、换源弹层）首轮优先放在 `ReaderPage.slint` 内部；只有被第二个页面复用或确认需要独立文件时才抽到 `components/`。
- 不为未实现页面提前建 `ui/pages/` 文件；迁移到哪一批再建对应页面。
- 所有新文件按业务域名命名，不新建 `vs01/`、`vs02/` 等切片目录。

## 3. 文件职责与拆分落位

### 3.1 `src/main.rs`

只保留：

- `data_dir()` 与数据目录准备；
- `ReaderSliceHost` 装配；
- 调用 `shell::run(...)`；
- 注册 `bindings` 与 `fixtures`。

移出：

- 所有 `window.on_*` 回调 → `bindings/<feature>.rs`；
- 全局窗口/快捷键 → `shell/window.rs`；
- 路由页面切换 → `navigation.rs` 与 `shell/overlay.rs`；
- 宽高常量与断点判断 → `layout.rs`；
- 过期文件头与窗口标题注释 → 迁移时清理。

### 3.2 `src/navigation.rs`

- 定义 `Route`：至少覆盖书架、阅读、搜索、详情、书源、订阅源、订阅文章、订阅阅读、首页、书签、规则、维护、导入；
- `RouteStack`：`current`、`push`、`replace`、`back`、`pop`；页面返回栈遵循 `XY-DESIGN-003 §2.4`（仅页面地图参考）与 `XY-ARCH-008 §4.2`；
- 记录 `页面 ID + 切片状态` 映射，未落地页面不暴露死入口；
- 浮层（换源、阅读菜单/抽屉、全局 Dialog/Snackbar）不进入 `Route` 页面栈，统一由 `shell/overlay.rs` 的关闭顺序管理；`XY-DESIGN-006 §4.7` 规定的 10 级关闭顺序落在 Shell，不写进 Feature。

### 3.3 `src/layout.rs`

- 实现 `LayoutClass`：`Compact <600`、`Medium 600–839`、`Expanded 840–1199`、`Large 1200–1599`、`ExtraLarge >=1600`；
- 只根据窗口有效宽度计算，不读取显示器分辨率，不写入共享 Feature；
- 提供 `reader_max_width` 等布局参数供 Shell 传给页面；
- `XY-DESIGN-005` 的 `1280×800` 默认窗口、`720×520` 最小窗口、尺寸记忆归 W1 落地；拆分批次建立 `layout.rs` 与常量，不把 W1 改窗口行为与结构拆分混成一次提交（除非该批明确按 W1 验收）。

### 3.4 `src/shell/`

- `window.rs`：窗口创建、事件循环、`on_app_background`/关窗保存、快捷键路由、尺寸记忆入口；
- `overlay.rs`：全局浮层栈、Snackbar/Dialog、`Esc` 关闭当前最上层、遮罩关闭、阅读页浮层关闭顺序协调；
- `mod.rs`：对外暴露 `run()` 与 Shell 初始化。

### 3.5 `src/bindings/`

按业务域承接 callback，只做“Feature 快照 → Slint 属性/模型”和“用户意图 → Host/Feature 命令”，不复制业务状态：

| Binder | 承接内容 |
|---|---|
| `bookshelf.rs` | 书架列表/分组/筛选、置顶、删除、打开阅读 |
| `search.rs` | 搜索状态、执行搜索、选择结果 |
| `book_detail.rs` | 详情、加入书架、更新目录、从详情打开阅读 |
| `source.rs` | 书源导入、列表、选中、编辑、启停、保存/取消 |
| `subscription.rs` | 订阅源、类型切换、添加/刷新、文章列表、订阅阅读与媒体状态 |
| `reader.rs` | 打开阅读、阅读快照、翻页/切章、保存、目录/书签/设置/换源的阅读页协调 |
| `bookmark.rs` | 书签列表、跳转、删除、当前屏书签状态 |
| `settings.rs` | 字号、字体、行距、段距、缩进、主题、翻页方式、重置与持久化 |
| `book_switch.rs` | 换源候选加载、切换、错误与消息 |
| `home.rs` | 首页推荐、最近阅读、续读、阅读记录、来源切换 |
| `rule.rs` | 规则中心分类、编辑器、启停、删除、替换净化 |
| `maintenance.rs` | 清缓存、备份/恢复、诊断、维护入口 |
| `import_book.rs` | 本地 TXT 导入、添加 URL、导入消息与错误 |

### 3.6 `ui/app.slint`

- 只保留根 `Window`、主题引用、`route`（或 `Route` 投影）属性、RouteHost 页面切换、全局浮层/Snackbar；
- 页面自身属性与回调定义在各自 `ui/pages/*.slint`，`app.slint` 只做装配；
- 删除 `in-reader` / `in-sources` 等 13 个页面布尔值；过渡期保留的旧页面条件只能减少，不能新增；
- 窗口标题改为与业务域一致的通用标题，不再写“VS-05 订阅阅读”。

## 4. 分批迁移顺序

| 批次 | 范围 | 主要产物 | 退出条件 |
|---|---|---|---|
| R-2a 骨架 + 书架页 | `navigation.rs`、`layout.rs`、`shell/`、`theme.slint`、`BookshelfPage.slint`、`bindings/bookshelf.rs` | 建立 Shell/RouteHost/主题；书架页按新规范重做并保留现有打开、置顶、删除、筛选流程 | 验证“Feature 快照 → Slint Model → callback → 命令”闭环；其他页面保持原功能；旧布尔值只减不增 |
| R-2b 纸墨阅读页 | `ReaderPage.slint`、`bindings/reader.rs`/`settings.rs`/`bookmark.rs`/`book_switch.rs` | 按 `XY-DESIGN-006` 整体重做纸墨阅读页；换源作为阅读页浮层；阅读相关回调迁出 `main.rs` | 阅读页按 `XY-DESIGN-006` 可操作；不得把旧 `app.slint` 阅读页块原样平移 |
| R-2c 搜索/详情/书源/导入 | `SearchPage`、`BookDetailPage`、`SourcePage`、`ImportPage` 与对应 Binder | 页面按新主题/布局重做，流程保持业务等价；迁出对应回调 | 对应布尔值逐个删除；`main.rs` 回调数量下降 |
| R-2d 订阅 + 首页 | `SubscriptionSourcesPage`、`SubscriptionArticlesPage`、`SubscriptionReaderPage`、`HomePage` | 订阅三页与首页按新规范重做并迁出 Binder | 对应页面条件与回调清零 |
| R-2e 书签/规则/维护 + 收尾 | `BookmarksPage`、`RulePage`、`MaintenancePage`；删除过渡布尔值、清理过期标题注释 | 剩余页面迁完；`app.slint` 仅剩根壳/RouteHost；`main.rs` 仅剩入口与注册 | `app.slint` 无 `in-*` 页面树；`main.rs` 无页面回调；构建与测试通过 |

迁移纪律：

1. 每批开始前先自查上一批遗留与文件行数；
2. 新页面不得再加进 `app.slint`，新回调不得再加进 `main.rs`；
3. 每批跑 `cargo fmt`、`cargo check`、对应测试，并更新实现记录与 `00-项目文档总索引.md`；
4. 后端未提供的换源校验/分组/缓存/日志能力按 `XY-DESIGN-006 §7` 保留真实缺口，不在 UI 中假造成功；
5. 历史 MD3 原型已作废，不作为本次拆分和页面实现依据；`XY-DESIGN-003` 仅用于页面编号地图参考。

## 5. 结论

本次检查确认：拆分对象是两个大文件，但目标结构不按切片切文件；采用“入口 / AppState / navigation / layout / shell / bindings / pages / components”的分层 + 业务域组织；按 `XY-ARCH-008 §11` 先以“骨架 + 书架页”验证闭环，再迁移并按 `XY-DESIGN-006` 重做纸墨阅读页，其余页面按批次迁移并同步重做界面。该方案与 `XY-ARCH-007 §2.6`、`XY-ARCH-008 §5/§9/§11`、`XY-DESIGN-005/006` 一致，作为后续 UI 拆分与代码评审的基线记录。

## 6. 实施记录（2026-12-24，R-2a）

### 6.1 本批完成

- 新增 `src/navigation.rs`：登记 `Route` 全量页面域，提供 `RouteStack`（`current` / `push` / `replace` / `back` / `clear_to`）与返回栈默认根 `Shelf`；
- 新增 `src/layout.rs`：提供 `LayoutClass` 五档断点（`<600` / `600–839` / `840–1199` / `1200–1599` / `>=1600`），保留拆分阶段窗口常量并登记 W1 目标尺寸常量，不改动窗口默认行为；
- 新增 `src/shell/{mod.rs,window.rs,overlay.rs}`：接管窗口创建、`LayoutClass` 注入、关窗保存与 `OverlayStack`；窗口标题改为“星阅”；
- 新增 `ui/theme.slint`：纸墨主题颜色、圆角、间距与字号 Token；
- 新增 `ui/pages/BookshelfPage.slint`：按新主题重做书架页，保留打开、置顶（二次确认前状态提示）、删除确认、搜索筛选、分组筛选及既有页面入口；`shelf-error` 与 `shelf-message` 分离反馈；
- `src/app_state.rs` 增加 `routes` 与 `overlays`；
- `src/bindings/bookshelf.rs` 新增 `install_callbacks`，将 `open_book`、`back_to_shelf`、`pin_book`、`delete_shelf_book`、`filter_shelf`、`filter_group` 六组回调从 `main.rs` 迁出，并完成 `RouteStack` 的 `Shelf ↔ Reader` 同步；
- `ui/app.slint` 用 `BookshelfPage` 组件替换旧书架页面块，新增根属性 `shelf-error` / `layout-class` / `current-route`；其他页面仍沿用过渡期页面布尔值，未新增布尔值。
- **自查修正（2026-12-24）**：R-2a 替换书架块时因整段范围误删了位于书架与阅读页之间的 11 个过渡页面（搜索、详情、书源、导入、订阅源、订阅文章、订阅阅读、首页、书签、规则中心、维护）。由于 `apps/reader-slice/` 未被 git 跟踪且无原始版本（`git show HEAD:apps/reader-slice/ui/app.slint` 不可用），已用调用原根属性/回调的简化过渡块恢复 11 页并补齐布局约束，保证主流程不被阻断；这些恢复块不是旧版原样，R-2c～R-2e 仍须按新规范逐页重做并迁出。

### 6.2 未改动边界

- 阅读页仍为旧界面，R-2b 才按 `XY-DESIGN-006` 整体重做 `ReaderPage.slint`；本批仅验证从书架打开阅读并返回书架的链路；
- 其他页面（搜索、详情、书源、导入、订阅三页、首页、书签、规则、维护）仍在过渡块中，对应 Binder 回调迁出留待 R-2c～R-2e；
- 默认窗口仍为拆分阶段的 `420×760`，`XY-DESIGN-005` 的 `1280×800` 默认尺寸与尺寸记忆归 W1；
- 分组筛选/换源校验/缓存统计/日志等后端未提供能力未在 UI 假造成功。

### 6.3 验证结果

- `cargo fmt --check` 通过；
- `cargo check` 通过、无警告；
- `cargo test`：3 项新增测试全部通过（返回栈、断点、浮层关闭顺序）；
- 界面实测：在虚拟显示器启动 `apps/reader-slice`，验证书架首屏渲染、“阅读 → 返回书架”路由闭环、“置顶 → 已置顶提示”交互；标题栏显示“星阅”。

### 6.4 行数变化

| 文件 | R-2a 前 | R-2a 后 |
|---|---:|---:|
| `src/main.rs` | 2373 | 2192 |
| `ui/app.slint` | 1849 | 539 |
| `src/bindings/bookshelf.rs` | 106 | 295（含迁入回调） |

### 6.5 自查发现的偏差

- R-2a 迁移书架块时整段替换误删了 11 个非阅读过渡页面，已在进入 R-2b 前完成简化恢复，并在 R-2b 阶段统一补 `VerticalLayout alignment: start` 修复页面纵向拉伸；
- 恢复页面仅保证路由不中断与关键入口可用，不视为已完成页面实现；`XY-IMPL-020` 后续批次验收不得将恢复页当作旧版原样保留。

结论：R-2a 退出条件满足，下一步进入 R-2b 纸墨阅读页与阅读相关 Binder 拆分。


## 7. 实施记录（2026-12-24，R-2b）

### 7.1 本批完成

- 新增 `ui/pages/ReaderPage.slint`（667 行）：按 `XY-DESIGN-006 v1.0` **整体重做**纸墨阅读页，不再沿用旧 `app.slint` 阅读页块；包含正文首屏章名与页脚进度、沉浸/展开 chrome、三行顶栏（左上目录与返回、右上 ⋮、居中书名、章节与来源浮层）、底栏（翻屏、上一章/目录/设置/下一章）、右上三点操作菜单、左侧目录/书签双页签抽屉、阅读设置面板、离线缓存缺口弹窗、换源底部弹层（顶部 ⋮/换源选项/校验/筛选入口、本地筛选框、候选列表与无候选提示）、错误与提示条。
- `ui/app.slint`（906 行）：用 `ReaderPage` 组件包装替换旧阅读页；新增阅读页根属性与回调，移除 `in-book-switch`；`SwitchCandidateItem` 移入并导出 `ReaderPage.slint`；`BookshelfPage` 条件去掉 `!root.in-book-switch`；11 个过渡页面保留并补 `alignment: start` 修复纵向拉伸。
- `src/app_state.rs`：增加 `toc_reversed`；`src/bindings/reader.rs` 在打开阅读成功时统一 `routes.replace(Route::Reader)` 并同步 `current-route`。
- `src/bindings/reader.rs`（540 行）重写阅读 Binder：`apply_snapshot` 投影正文/页码/进度；`refresh_reader_meta` 投影来源、章节原链接、章节列表（含正倒序）、本书书签与当前屏书签状态；`install_reader_callbacks` 注册翻页、切章、保存、目录刷新/倒序/章节跳转、书签跳转删除、切换书签、刷新当前章、清理缓存、提示条回调；`clear_chapter_cache` 统一到阅读 Binder，并保留维护页快照刷新。
- `src/bindings/settings.rs`（176 行）：新增 `install_settings_callbacks`，迁出字号、字体、行距、段距、缩进、主题、翻页模式、恢复默认回调。
- `src/bindings/bookmark.rs`（202 行）：新增 `install_bookmark_callbacks`，迁出全局书签页与当前屏书签切换回调；删除旧 `refresh_bookmark_indicator`，书签当前状态统一由 `refresh_reader_meta` 投影。
- `src/bindings/book_switch.rs`（202 行）：换源改为阅读页底部弹层 Binder；打开时加载真实候选并投影到 `SwitchCandidateItem`，按查询本地过滤；选择当前来源提示已在使用，选择其他来源调用 `BookSwitchFeature::switch_to`，成功后关闭浮层并重新打开阅读；打开浮层时清除旧提示条。
- `src/main.rs`（2192 → 1698 行）：移除已迁出的翻页、设置、书签、换源与清缓存回调块，改为注册 `install_bookshelf_callbacks`、`install_reader_callbacks`、`install_settings_callbacks`、`install_bookmark_callbacks`、`install_book_switch_callbacks`。
- 界面实测中修复：正文 `VerticalLayout` 顶部异常留白；设置面板头部按钮纵向拉伸与高度自适应；提示条高度/文字不显示、3 秒自动消失与按面板动态定位；换源顶部 ⋮ 菜单向下溢出屏幕改为向弹层上方弹出；目录倒序切换重复 `RefCell::borrow_mut` 崩溃。

### 7.2 后端缺口与后续边界

按 `XY-DESIGN-006 §7`，以下能力当前共享 Feature 未提供，UI 不假造成功，保留入口或缺口说明：

- 换源逐条校验进度、作者/详情/目录校验结果与失败原因、8 项换源选项、书源分组筛选、候选扩展元数据 —— 保留入口并在点击时提示暂不可用；
- 单源置顶/禁用/详情、章节级缓存统计/逐章缓存与重新分段、阅读日志持久化与日志弹窗、阅读设置中的字距/页宽/边距/自动翻页 —— 保留缺口提示；
- 当前本地示例仅有单一来源，换源弹层显示真实 `load_candidates` 结果「暂无其他可用书源」；候选切换与当前来源提示路径已接通，跨来源切换需在线书源数据复测；
- 书签后端按 `chapter_offset` 存储，尚无跨章节页号映射；抽屉暂按「偏移 N · 摘录」和「按章节与偏移排序」展示，跳转按章节与偏移恢复，不伪造「第 N 屏」；
- 目录刷新时间后端未提供，副标题展示真实「共 N 章 · 来源：<书源名>」；
- `XY-DESIGN-006 §4.7` 的键盘 `Esc` 与 `PageUp/PageDown` 路由按 `XY-IMPL-020 §3.4` 归 Shell/快捷键批次，随 `shell/window.rs` 与 `shell/overlay.rs` 统一接入；
- 其余 11 个页面仍为 R-2a 恢复的简化过渡块，R-2c～R-2e 须按新规范重做并迁出，不能原样平移。

### 7.3 验证结果

- `cargo fmt --check` 通过；
- `cargo check` 通过、无警告；
- `cargo test`：3 项测试全部通过（导航返回栈、布局断点、浮层关闭顺序）；
- `cargo build` 通过；
- 界面实测（虚拟显示器，数据目录 `/tmp/xy-r2b-check`）：
  - 书架 → 阅读页闭环、沉浸首屏章名与页脚进度、点击中间显隐 chrome；
  - 左右翻页（第 1/5 → 第 2/5 屏，后续屏不显示章名）、下一章（第三章）、目录章节跳转（第二章）；
  - 左侧抽屉目录/书签页签、书签数量徽标、正序/倒序切换、空态、书签跳转与删除、重启后书签持久化；
  - 三点菜单：添加书签状态同步、刷新当前章并提示、离线缓存弹窗、换源底部弹层与顶部 ⋮ 菜单、缺口提示条自动消失且不遮挡弹层；
  - 阅读设置面板：字号、行距/段距/缩进/字体入口、纸张/护眼/深色主题切换、恢复纸张、保存进度提示；
  - 过渡页面 smoke：书架、书源管理、发现/搜索、首页、维护可进入并返回，布局拉伸已修复。

### 7.4 行数变化

| 文件 | R-2a 后 | R-2b 后 |
|---|---:|---:|
| `src/main.rs` | 2192 | 1698 |
| `ui/app.slint` | 539 | 906（含 11 个恢复过渡页，待 R-2c～R-2e 重做） |
| `ui/pages/ReaderPage.slint` | — | 667 |
| `src/bindings/reader.rs` | 原阅读回调在 `main.rs` | 540 |
| `src/bindings/settings.rs` | — | 176 |
| `src/bindings/bookmark.rs` | 原书签回调在 `main.rs` | 202 |
| `src/bindings/book_switch.rs` | 旧页面式实现 | 202 |

结论：R-2b 纸墨阅读页与阅读相关 Binder 退出条件满足；下一步进入 R-2c（搜索、详情、书源、导入）迁移与界面重做，按 `XY-IMPL-020 §4` 顺序推进。


## 8. 实施记录（2026-12-24，R-2c 搜索 / 详情 / 书源 / 导入）

### 8.1 本批完成

- 新增并导出 `ui/pages/SearchPage.slint`（172 行）：纸墨搜索页，包含返回书架、标题说明、搜索框、空态、消息条与结果卡片；结果卡片使用 `TouchArea` 点击进入详情；导出 `SearchResultItem` 到根组件。
- 新增 `ui/pages/BookDetailPage.slint`（206 行）：纸墨书籍详情页，包含标题栏（返回标签 + 更新目录）、加载空态、作品信息卡、加入书架卡（分组输入 / 加入书架 / 开始阅读）、消息条与目录摘要卡；再次导出在根组件供 Rust 与 `app.slint` 使用。
- 新增 `ui/pages/SourcePage.slint`（299 行）：纸墨书源管理页，包含返回书架、导入书源折叠按钮、JSON 粘贴导入卡、空态与书源列表卡片；书源编辑用底部弹层（名称 / URL / 备注 / 分组 / 启用与探索切换 / 保存与取消），高度 `Math.min(root.height - 24px, 336px)`。
- 新增 `ui/pages/ImportPage.slint`（159 行）：纸墨导入页，包含“本地 TXT”与“添加网络地址”两个卡片，以及成功 / 错误消息条。
- `ui/app.slint`（906 → 783 行）：删除旧的搜索、详情、书源、导入过渡页面块与根 `SourceItem` / `SearchResultItem` 定义，导入并重新导出四个新页面；按 `current-route == 2 / 3 / 4 / 12` 渲染对应页面；删除 `in-search`、`in-detail`、`in-sources`、`in-import` 四个旧布尔值；`BookshelfPage` 条件补 `root.current-route == 0`。
- 新增 `src/bindings/import_book.rs`（82 行）：迁出 `open_import`、`close_import`、`import_local_txt`、`add_book_url`；打开 / 关闭时同步 `Route::Import`（code 12）与 `Shelf`。
- 扩展 `src/bindings/search.rs`（29 → 139 行）：保留 `apply_search_state`，新增 `install_search_callbacks`，迁出 `open_search`、`run_search`、`select_search_result`、`close_search`；打开时重置搜索状态并压入 `Route::Search`（code 2），选择结果加载详情并压入 `Route::BookDetail`（code 3）。
- 扩展 `src/bindings/book_detail.rs`（70 → 188 行）：保留 `apply_detail_state`，新增 `install_book_detail_callbacks`，迁出 `close_detail`、`add_to_shelf`、`update_catalog`、`read_detail_book`；从首页进入时返回回首页，从搜索进入时按返回栈回到搜索；开始阅读复用 `open_reading`。
- 扩展 `src/bindings/source.rs`（35 → 207 行）：保留 `apply_source_snapshot`，新增 `install_source_callbacks`，迁出 `open_sources`、`close_sources`、`import_sources`、`select_source`、`toggle_edit_enabled`、`toggle_edit_explore`、`save_source`、`cancel_source_edit`；进入时同步 `Route::Source`（code 4），返回时回 `Shelf`。
- `src/bindings/mod.rs`：导出新 Binder 模块并新增 `reset_route_to_shelf`，供尚未迁移的布尔页面（订阅、首页、书签、规则、维护）重置当前路由，避免旧页面布尔值与新路由页叠层。
- `src/bindings/home.rs` / `bookmark.rs` / `rule.rs`：清理已删除属性 setter 调用，改为 `reset_route_to_shelf`；`open_home_view` 同步将路由重置到书架根，首页推荐 / 最近阅读进入详情时写入 `Route::BookDetail` 与 `detail_from_home`。
- `src/main.rs`（1698 → 1215 行）：删除已迁出的 20 个回调块，改为注册 `install_search_callbacks`、`install_book_detail_callbacks`、`install_source_callbacks`、`install_import_book_callbacks`；`on_open_home_detail` / `on_open_home_book_detail` 改为压入 `Route::BookDetail` 并同步 `current-route`；恢复并保留规则中心与首页原有回调（见 8.3 自查）。
- **自查修正（2026-12-24）**：裁剪 `main.rs` 回调块时，脚本的块边界定位误伤了规则中心与首页的若干回调（`open_rules`、`close_rules`、`select_rule_kind`、`new_rule`、`edit_rule`、`toggle_rule`、`cancel_rule_edit`、`save_rule`、`open_home`、`cycle_home_source`、`open_home_detail`、`open_home_book_detail`）。已依据原实现完整恢复，并按 R-2c 路由规则重写首页详情入口；随后 `cargo check` / `cargo test` / `cargo build` 全部通过，首页推荐 → 详情 → 返回首页路径实测正常。

### 8.2 实测结果

- `cargo fmt --check` 通过；
- `cargo check` 通过、无警告；
- `cargo test`：3 项测试全部通过；
- `cargo build` 通过；
- 界面实测（虚拟显示器，数据目录 `/tmp/xy-r2c-check`）：
  - 搜索页：从书架进入，空态与说明正常，输入关键词点击搜索显示“没有找到匹配的书籍”空结果消息（本地示例源不参与在线搜索）；
  - 详情页：从首页推荐进入，作品信息、目录摘要、分组输入、加入书架、更新目录、开始阅读均正常；“已加入书架 · 已写入 4 章”“目录已更新，共 4 章”反馈正确；加入后书架出现新书；“开始阅读”进入纸墨阅读页；详情“← 首页”返回首页正确；
  - 书源管理页：空态与 JSON 导入卡正常；粘贴 Legado JSON 导入 `TestSource` 成功并显示汇总“新增 1，更新 0，失败 0”；列表卡片进入编辑弹层，名称 / URL / 备注 / 分组预填正确；切换启用状态并保存后列表显示“已停用”与“已保存书源「TestSource」”；重启后书源持久化；
  - 导入页：本地 TXT 与网络地址两卡片布局完整；输入非法 URL 显示错误消息条；返回书架路由正常；
  - 旧布尔页面 smoke：首页进入与返回正常；规则 / 书签 / 维护继续走旧布尔页面并通过 `reset_route_to_shelf` 避免与新路由页叠加。

### 8.3 已知边界与下一步

- 搜索页在有结果时的“结果卡片 → 详情 → 返回搜索”路径依赖可返回结果的在线书源；当前本地示例源与测试源不具备可用在线搜索，未在界面实测该点击路径，待在线书源接入后复测；代码路径已接通 `select_search_result` 与返回栈。
- 详情页的 `update-catalog` / 开始阅读及首页详情入口已实测；规则中心完整交互随 R-2e 页面重做复测；
- 书源管理暂未实现置顶 / 删除 / 分组筛选 / 逐条校验，仍保留当前 Feature 提供的导入与编辑启停能力；不伪造后端未提供能力；
- 双栏布局仍待 W1（窗口固定 `420×760`，页面已按 `layout-class` 预留 padding 与内容最大宽度）；
- 过渡页面剩余 7 个（订阅三页、首页、书签、规则、维护），按 `XY-IMPL-020 §4` 进入 R-2d（订阅 + 首页）与 R-2e（书签 / 规则 / 维护 + 收尾）。

### 8.4 行数变化

| 文件 | R-2b 后 | R-2c 后 |
|---|---:|---:|
| `src/main.rs` | 1698 | 1215 |
| `ui/app.slint` | 906 | 783 |
| `ui/pages/SearchPage.slint` | — | 172 |
| `ui/pages/BookDetailPage.slint` | — | 206 |
| `ui/pages/SourcePage.slint` | — | 299 |
| `ui/pages/ImportPage.slint` | — | 159 |
| `src/bindings/search.rs` | 29 | 139 |
| `src/bindings/book_detail.rs` | 70 | 188 |
| `src/bindings/source.rs` | 35 | 207 |
| `src/bindings/import_book.rs` | — | 82 |

结论：R-2c 搜索、详情、书源、导入四页迁移与界面重做退出条件满足；四个旧页面布尔值已删除，`main.rs` 回调继续下降；下一步进入 R-2d（订阅三页 + 首页）。

## 9. 实施记录（2026-12-24，R-2d 订阅三页 + 首页）

### 9.1 本批完成

- 新增并导出 `ui/pages/SubscriptionSourcesPage.slint`（176 行）：纸墨订阅源页，包含返回书架 / 标题说明、添加订阅源卡（类型切换、URL / 名称 / 分组输入、添加按钮）、消息条、空态与可点击订阅源卡片；导出 `SubscriptionSourceItem`。
- 新增并导出 `ui/pages/SubscriptionArticlesPage.slint`（132 行）：纸墨订阅条目页，包含返回订阅、当前源标题与刷新、消息条、空态与条目卡片（显示未读 / 进度并进入订阅阅读器）；导出 `SubscriptionArticleItem`。
- 新增并导出 `ui/pages/SubscriptionReaderPage.slint`（139 行）：纸墨订阅阅读页，包含返回条目 / 刷新、标题与状态条、消息条、正文 ScrollView；媒体类条目提供“减少进度 / 增加进度 / 保存进度 / 标记已读”，文章类条目提供“上一页 / 下一页 / 保存进度 / 标记已读”；`scroll-height` 按消息条是否显示自适应（`root.height - 316px / 274px`）。
- 新增并导出 `ui/pages/HomePage.slint`（231 行）：纸墨首页，包含返回书架 / 刷新、推荐源切换、统计、错误条、推荐 / 最近阅读 / 阅读记录三组列表与空态；导出 `HomeRecommendItem` / `HomeRecentItem` / `HomeRecordItem`；`scroll-height` 按错误条自适应（`root.height - 210px / 170px`）。
- `ui/app.slint`（783 → 647 行）：导入并重新导出四个新页面与结构体；删除旧的订阅三页 / 首页过渡页面块与根结构体定义；按 `current-route == 5 / 6 / 7 / 8` 渲染四个新页面；删除根属性 `in-subscription`、`in-subscription-articles`、`in-subscription-reader`、`in-home`；`BookshelfPage` 条件补 `root.current-route == 0 && !root.in-reader && !root.in-maintenance && !root.in-bookmarks && !root.in-rules`。
- 扩展 `src/bindings/subscription.rs`（→ 670 行）：新增 `install_subscription_callbacks`，迁出订阅源 / 条目 / 阅读器 13 个回调（打开 / 关闭订阅源、类型切换、添加、选择源、刷新源、返回订阅、打开条目、关闭阅读器、上 / 下一页、保存进度、标记已读）；路由顺序为 `Shelf → SubscriptionSources(5) → SubscriptionArticles(6) → SubscriptionReader(7)`，返回时用返回栈并校验回退目标，异常时回退到 `SubscriptionSources` / `SubscriptionArticles`。
- 改写 `src/bindings/home.rs`（→ 272 行）：`open_home_view` 清理到书架根后压入 `Route::Home(8)`，移除旧页面布尔 setter；新增 `install_home_callbacks`，迁出首页 7 个回调（打开 / 刷新 / 推荐源切换 / 推荐详情 / 最近阅读详情 / 返回 / 打开书籍）；首页推荐与阅读记录进入详情时保持 `detail_from_home = true`、`routes.clear_to(Route::BookDetail)` 与 `current-route = 3`，详情“← 首页”返回首页。
- `src/bindings/book_detail.rs` / `bookmark.rs` / `rule.rs`：清理 `set_in_home(false)` 与 `set_in_subscription*` 残留调用；全工程已无 `set_in_subscription*` / `set_in_home` 残留。
- `src/main.rs`（1215 → 607 行）：删除已迁出的 20 个回调块（订阅 13 个 + 首页 7 个），改为注册 `install_subscription_callbacks`、`install_home_callbacks`；移除维护页打开时过时的订阅布尔 setter 与未使用导入；`main.rs` 仅保留入口、装配与尚未迁移页面（书签 / 规则 / 维护）的回调。

### 9.2 实测结果

- `cargo fmt --check` 通过；
- `cargo check` 通过、无警告；
- `cargo test`：3 项测试全部通过；
- `cargo build` 通过；
- 界面实测（虚拟显示器，数据目录 `/tmp/xy-r2d-check`）：
  - 订阅源页：空态正常；类型按钮循环切换正常（文章 → 音频 → 视频 → 漫画 → 文章）；添加 `TestFeed`（URL `https://example.invalid/rss.xml`，分组 `news,tech`）成功并显示“订阅源已添加”，列表显示“文章 · https://example.invalid/rss.xml”“分组：news / tech · 尚未刷新”；添加音频源 `AudioFeed`（`https://audio.test/feed.xml`）正常；
  - 订阅条目页：点击订阅卡片进入条目页，初始空态；点击“刷新”成功（本地 host 夹具返回 3 条），消息“刷新完成：拉取 3 条，新增 3，更新 0”，列表显示“星阅周刊 · 第 3/2/1 篇”（文章、未读、进度 0）；
  - 订阅阅读器（文章）：点击第 3 篇进入，显示第 1/12 页、字符偏移 0 与正文；点击下一页变为第 2/12 页、字符偏移 408，消息“已保存阅读进度”；返回条目页显示进度 408，再返回订阅源页显示“最近刷新成功”；
  - 订阅阅读器（音频）：打开“夜谈音频 · 第 2 期”显示音频占位、媒体地址与进度 0%；点击“增加进度”后点击“标记已读”，状态条显示“音频占位播放 · 进度 100% · 已读”，消息“已标记已读”；
  - 首页：初始显示推荐 3 条及最近阅读 / 阅读记录空态；点击推荐源切换后筛选为“星阅示例源”2 条；刷新、推荐进入详情、详情“← 首页”返回首页均正常；阅读示例书后返回首页显示统计“已读 1 本 · 累计 10 秒 · 0 字”、最近阅读“星阅示例书 · 星阅 / 第一章 初见星阅 · 累计 10 秒”、阅读记录“星阅示例书 · 第 1 章 / 10 秒 · 0 字”；点击阅读记录进入详情并返回首页正常。

### 9.3 已知边界与下一步

- 订阅阅读器对文章类条目点击“标记已读”仍走迁移前既有逻辑（只处理 `MediaReady`），会提示“操作失败”；本批未改后端语义，保持业务等价，待 Feature 补齐文章已读进度能力后再接；
- 订阅源刷新当前借助 host 的本地示例夹具（`example.invalid` / `audio.test`）返回数据，用于验证界面链路，并非真实网络拉取；不伪造后端未提供能力；
- 剩余过渡页面 3 个（书签、规则、维护），按 `XY-IMPL-020 §4` 进入 R-2e 重做并迁出 Binder，删除 `in-bookmarks`、`in-rules`、`in-maintenance`；`in-reader` 仍作为阅读页包装，待收尾时结合 `XY-IMPL-020 §4` 评估；
- 双栏布局仍待 W1（窗口固定 `420×760`，页面已按 `layout-class` 预留 padding 与内容最大宽度）。

### 9.4 行数变化

| 文件 | R-2c 后 | R-2d 后 |
|---|---:|---:|
| `src/main.rs` | 1215 | 607 |
| `ui/app.slint` | 783 | 647 |
| `ui/pages/SubscriptionSourcesPage.slint` | — | 176 |
| `ui/pages/SubscriptionArticlesPage.slint` | — | 132 |
| `ui/pages/SubscriptionReaderPage.slint` | — | 139 |
| `ui/pages/HomePage.slint` | — | 231 |
| `src/bindings/subscription.rs` | — | 670 |
| `src/bindings/home.rs` | — | 272 |

结论：R-2d 订阅三页与首页迁移、界面重做退出条件满足；四个旧页面布尔值已删除，`main.rs` 与 `app.slint` 继续下降；下一步进入 R-2e（书签 / 规则 / 维护 + 收尾）。


## 10. 实施记录（2026-12-24，R-2e 书签 / 规则 / 维护 + 收尾）

### 10.1 R-2c / R-2d 复查与收尾修正

- 复查 R-2c（搜索、详情、书源、导入）与 R-2d（订阅三页、首页）页面、Binder 与路由：页面组件均为独立文件、无旧 `in-*` 布尔残留，路由 code 与 `Route` 对齐，返回栈与异常回退逻辑保持一致；`cargo fmt --check`、`cargo check`、`cargo test`、`cargo build` 全部通过，未发现阻断性缺陷。
- 发现并修正的遗留问题：
  - `in-reader` 布尔值从 R-2b 延续到尾部，且被书源、搜索、订阅、首页、书源切换等 8 个 Binder 引用；本批统一改为 `current-route == 1` 驱动，并删除所有 `set_in_reader` / `get_in_reader` 调用；
  - `open_reading` 未清空 `reader-toast`，重新进入阅读页时会残留上次操作提示（实测出现“已添加书签”）；已在打开阅读会话时清空；
  - 书签页与规则页打开时会显示上次操作留下的瞬态消息；已在 `open_bookmarks_view` / `open_rules_view` 清空瞬态消息，错误信息仍按快照保留；
  - 维护页与规则编辑卡固定高度留白过大；已按消息条数量和规则类型收紧卡片高度，实测按钮完整可见且无遮挡。

### 10.2 本批完成

- 新增并导出 `ui/pages/BookmarksPage.slint`（176 行）：纸墨书签页，包含返回书架、说明、消息 / 错误条、空态与书签卡片；卡片左侧可点击跳转，右侧独立“删除”按钮；导出 `BookmarkItem`。
- 新增并导出 `ui/pages/RulePage.slint`（373 行）：纸墨规则中心，包含返回书架、新建、替换净化 / TXT 目录 / 词典三个分类页签、消息 / 错误条、空态与规则列表卡片；编辑态按分类显示对应字段（替换净化含正则 / 范围开关、TXT 目录含章节 / 卷 / 示例、词典含 URL / 显示规则），提供启用 / 排序、保存与取消；导出 `RuleItem`。
- 新增 `ui/pages/MaintenancePage.slint`（261 行）：纸墨维护页，包含返回书架、说明、“缓存与诊断”卡（清空章节缓存 / 导出诊断及消息）、“备份与恢复”卡（最近备份、导出备份、从备份恢复 → 确认恢复 / 取消）与“功能入口”卡（书签、阅读记录、替换净化、TXT 目录、词典）。
- `ui/app.slint`（647 → 543 行）：导入并重新导出三个新页面与结构体；删除旧的 `in-bookmarks` / `in-rules` / `in-maintenance` 过渡页面块与根结构体定义；按 `current-route == 9 / 10 / 11` 渲染三个新页面；删除根属性 `in-reader`、`in-bookmarks`、`in-rules`、`in-maintenance`；`BookshelfPage` 条件改为 `root.current-route == 0`；`ReaderPage` 条件改为 `root.current-route == 1`；`app.slint` 仅保留根壳、RouteHost 页面装配与根回调转发，不再包含 `in-*` 页面树。
- `src/bindings/bookmark.rs`（196 → 198 行）：`open_bookmarks_view` 改为重置书架根后压入 `Route::Bookmarks`（code 9）；关闭书签返回书架根并刷新书架；书签跳转复用 `open_reading`，不再操作旧布尔值。
- 扩展 `src/bindings/rule.rs`（151 → 428 行）：`open_rules_view` 改为重置书架根后压入 `Route::Rules`（code 10）；新增 `install_rule_callbacks`，迁出规则中心 13 个回调（打开 / 关闭、分类切换、新建、编辑、删除、启停、取消编辑、保存、正则 / 标题范围 / 正文范围 / 启用开关），保留排序与超时整数校验及错误展示。
- 扩展 `src/bindings/maintenance.rs`（23 → 227 行）：新增 `install_maintenance_callbacks`，迁出维护页 8 个回调（打开 / 关闭、导出备份、导出诊断、恢复备份、取消恢复、功能入口跳转，以及从 `reader.rs` 迁入的清空章节缓存）；打开维护页重置书架根并压入 `Route::Maintenance`（code 11）；恢复备份成功时刷新设置与书架；清缓存回调在阅读页路由下继续显示阅读页 Toast，在维护页展示维护消息。
- 精简 `src/bindings/reader.rs`（540 → 513 行）：移除 `in-reader` 赋值与清缓存回调，打开阅读时清空 `reader-toast`；`clear-chapter-cache` 回调统一由维护 Binder 注册。
- `src/bindings/{book_switch,bookshelf,home,import_book,search,source,subscription}.rs`：移除全部 `set_in_reader` 残留；`src/bindings/mod.rs` 与 `src/navigation.rs` 更新已过期的“过渡/布尔页面”注释。
- `src/main.rs`（607 → 162 行）：删除剩余规则中心与维护页闭包，仅保留数据目录准备、Host 装配、Shell 启动与 Binder 注册；新增 `install_rule_callbacks` / `install_maintenance_callbacks` 注册；文件头过期“VS-01 阅读续读”注释改为当前新基线入口说明。
- 收尾核验：全工程无 `in-reader` / `in-bookmarks` / `in-rules` / `in-maintenance` 及其他 `in-*` 页面布尔值，无 `set_in_*` / `get_in_*` 调用，`main.rs` 无 `window.on_*` 页面回调。

### 10.3 验证结果

- `cargo fmt --check` 通过；
- `cargo check` 通过、无警告；
- `cargo test`：3 项测试全部通过；
- `cargo build` 通过；
- 界面实测（虚拟显示器，数据目录 `/tmp/xy-r2e-check`，含重启后复测）：
  - 阅读页：书架打开示例书进入阅读页并展开顶栏正常；阅读页添加书签后返回书架正常；重启后再次打开阅读页，不再残留旧 Toast；
  - 维护页：初始布局与三张卡片完整；清空章节缓存、导出诊断、导出备份均显示对应消息与最近备份；“从备份恢复”首次点击进入确认态并显示覆盖提示，取消后退出确认态，再次进入确认态并确认恢复成功（恢复 18 个数据集）；重启后最近备份信息保留；
  - 功能入口：从维护页进入书签、阅读记录（首页）、替换净化均正常，目标页面“← 书架”返回书架根，新路由与书架不叠加；
  - 书签页：显示书签列表；删除书签后进入空态并提示“已删除书签”；重新添加书签后点击卡片跳转到阅读页；进入书签页不再显示上次“已加入书签”消息；
  - 规则中心：替换净化 / TXT 目录 / 词典三个分类页签切换正常；新建替换净化规则 `AdFilter`（分组 `general`、模式 `AD[0-9]+`、替换 `[AD]`）保存成功并显示在列表；停用后状态与列表按钮切换为“启用”，编辑打开时字段、启用状态均正确回填，取消编辑正常；新建 TXT 规则 `TxtRule`、词典规则 `DictRule` 保存成功，删除词典规则后返回空态；重启后规则持久化；收紧后的编辑卡保存 / 取消按钮完整可见；
  - 回归：首页仍显示统计、推荐、最近阅读与阅读记录；从首页返回书架正常；订阅页可正常进入并显示空态（与当前测试数据一致）。

### 10.4 已知边界与下一步

- 双栏布局与桌面窗口行为仍待 W1（当前窗口仍固定 `420×760`；页面已按 `layout-class` 调整 padding 与内容最大宽度）；
- 规则页编辑态在当前窄屏下隐藏列表改为整卡编辑；W1 宽屏可按 `XY-DESIGN-005` 扩展为左侧列表 + 右侧编辑表单；
- 真实网络 / JS 源尚未接入新基线；订阅刷新与书源搜索继续使用本地夹具验证，不伪造后端未提供能力；
- R-2d 文档已记录的“订阅文章类条目标记已读仍走迁移前后端逻辑（仅处理媒体条目）”边界保留，未在本批改后端语义；
- R-2e 完成后 `XY-IMPL-020 §4` 的收尾退出条件满足，下一步按 `XY-PLAN-006` 推进 Windows W1 桌面端、VS-16 发现页及剩余 P1 切片。

### 10.5 行数变化

| 文件 | R-2d 后 | R-2e 后 |
|---|---:|---:|
| `src/main.rs` | 607 | 162 |
| `ui/app.slint` | 647 | 543 |
| `ui/pages/BookmarksPage.slint` | — | 176 |
| `ui/pages/RulePage.slint` | — | 373 |
| `ui/pages/MaintenancePage.slint` | — | 261 |
| `src/bindings/bookmark.rs` | 196 | 198 |
| `src/bindings/rule.rs` | 151 | 428 |
| `src/bindings/maintenance.rs` | 23 | 227 |
| `src/bindings/reader.rs` | 540 | 513 |
| `src/bindings/home.rs` | 272 | 266 |

结论：R-2e 书签 / 规则 / 维护三页迁移与界面重做完成，R-2 全部页面拆分与路由化收口；`app.slint` 不再含页面布尔树，`main.rs` 不再含页面回调；下一步进入 Windows W1 桌面端与后续切片。


## 11. 实施记录（2026-12-24，Windows W1 桌面入口、宽屏界面与双栏）

> **2026-12-25 审查更正**：`XY-AUDIT-002` 审查发现本节所述 W1 仍有 7 项 P0 阻断（跨断点状态、Medium 订阅单栏、入口可达、阅读浮层/返回、未保存确认、会话收尾、快捷键/路由恢复）及若干架构/视觉偏差；本节“桌面主目标满足”仅代表基础能力已落地，待 `W1-R` 整改完成后再更新为最终通过，后续整改记录见 `§12`（实施后追加）。

### 11.1 依据与范围

- 依据：`XY-DESIGN-005 v1.0`（断点、导航形态、双栏映射、快捷键与验收清单）、`XY-ARCH-008 v1.0`（Shell / 页面 / Binder 分层）、`XY-DESIGN-006 v1.0`（纸墨阅读页）、`XY-ARCH-007 v1.2`（目录组织）。
- 范围：Windows 桌面入口的窗口尺寸与记忆、LayoutClass 动态计算、导航形态切换、宽屏列表-详情双栏（含订阅三栏工作区）、阅读视口动态重排与限宽、桌面快捷键与 Esc 逐层语义；不新增 VS 业务切片，不改写旧 `apps/android`。

### 11.2 本批完成

- **窗口与尺寸记忆（Shell）**
  - `src/layout.rs`（101 行）：常量默认 `1280×800`、最小 `720×520`、最大 `7680×4320`；`LayoutClass` 按有效宽度分为 Compact `<600`、Medium `600–839`、Expanded `840–1199`、Large `1200–1599`、ExtraLarge `≥1600`，并补充断点与阅读视口宽度单元测试。
  - `ui/app.slint` 根窗口去掉固定 `420×760`，改用 `preferred-width/height` 与 `min-width/height`；窗口实际大小由 Shell 创建时设置。
  - `src/shell/window.rs`（371 行）：重写窗口记忆，退出时向数据目录 `window-state.conf` 写入 `width/height/maximized`（最大化时保留常规尺寸）；启动恢复窗口尺寸与最大化状态；100ms 定时观察器同步 `LayoutClass`、尺寸记忆，尺寸稳定 3 个 tick 后按最新视口重新分页并刷新当前阅读页；关闭请求同时持久化窗口状态与阅读会话；调用 `set_maximized(true)` 延后到事件循环首帧后执行，修复启动时最大化不生效。
- **阅读视口动态重排（跨层端口）**
  - Core `ChapterLayoutPort` 增加默认 `update_viewport`；`LoadChapter` 转发更新；Platform `TextChapterLayout` 将 `LayoutOptions` 改为 `Mutex` 并实现视口更新；Core `LoadChapter` / Feature `ReaderFeature::apply_viewport` / Host `update_reader_viewport` 贯通；新增单元测试 `viewport_update_changes_pagination`，重排保持当前字符偏移。
  - Reader 正文列限宽 `720px` 居中；窗口宽度变化后按有效阅读视口重新分页并在稳定后刷新，不丢失章节定位。
- **桌面导航壳与键盘**
  - 新增 `ui/components/AppNavigation.slint`（211 行）：Compact 底部栏、Medium/Expanded 80px Navigation Rail、Large/XL 240px 展开侧栏；仅显示已落地目标（书架、搜索、订阅、首页、维护），不为 P2/P5 建死入口；阅读页隐藏主导航并铺满。
  - 新增 `ui/components/EmptyPane.slint`（41 行）：双栏右栏无选中时的统一空态。
  - `src/shell/window.rs` 快捷键分发：`Ctrl+S` 阅读页立即保存（显示“已保存阅读进度”提示，仅阅读路由生效）、`Ctrl+W` 关闭窗口、`Ctrl+,` 打开维护、`Ctrl+F` 从书架进入搜索并在搜索页聚焦输入框（`search-focus-tick` + Timer 聚焦），`Alt+Left` 返回，`Space/PageDown/PageUp` 仅在阅读页翻页。
  - `ui/app.slint` 用根 `FocusScope` 包裹整个界面并设置 `forward-focus`；`Escape` 与 `Alt+Left` 走 `capture-key-pressed` 捕获阶段，修复焦点停留在 Button/LineEdit 时 Esc 被子控件吞掉的问题；`Escape` 在阅读页逐层关闭浮层、在书源/规则编辑右栏取消编辑、在双栏订阅工作区逐层清除右栏选择，其余页面返回上一级。
- **宽屏页面与双栏**
  - `ui/pages/BookshelfPage.slint`（255 行）：桌面网格改为 Flexbox 换行，按 LayoutClass 为 4/3/2/1 列并计算卡片宽度；书卡右键菜单（阅读/置顶/删除）；移除顶部重复主导航按钮，保留书源管理、规则中心、维护、筛选、导入/URL 入口。
  - `ui/pages/SourcePage.slint`（413 行）：拆出 `SourceListPanel` / `SourceEditorPanel`；宽屏左列表 + 右编辑/空态双栏；窄屏保留书源列表与底部 Sheet 编辑；保留原有导入 JSON、启停、探索与保存/取消语义。
  - `ui/pages/RulePage.slint`（511 行）：拆出 `RuleListPanel` / `RuleEditorPanel`；宽屏左列表 + 右编辑/空态；窄屏用 `if` 切换列表与整卡编辑而非隐藏占位；为窄屏编辑面板增加固定高度裁剪容器并为 `ScrollView` 显式声明 `content-height`，修复编辑面板被挤出窗口与无法滚动到保存/取消的问题。
  - `ui/pages/SearchPage.slint`（185 行）：Expanded+ 左列表 + 右详情/空态双栏，右侧选中结果不压入 `BookDetail` 路由，关闭搜索清空右栏；搜索框支持 `Ctrl+F` 聚焦；窄屏保持单页进详情。
  - `ui/pages/ReaderPage.slint`（690 行）：正文列 `720px` 居中；增加 `escape-tick` 响应逐层关闭目录/书签/设置/换源等浮层。
  - `ui/pages/SubscriptionSourcesPage.slint`、`SubscriptionArticlesPage.slint`、`SubscriptionReaderPage.slint`：增加 `embedded` 形态供桌面工作区嵌入；Expanded 为源 + 文章/阅读双栏；Large 及以上阅读文章时为源 + 文章 + 阅读三栏；订阅源嵌入时收窄内边距并按工作区宽度铺满；Large 三栏宽度为 260 / 300 / 剩余阅读列，XL 为 300 / 360 / 剩余阅读列，保证 1280 宽屏阅读列可用。
  - 其余页面（Home / Bookmarks / Maintenance / Import / BookDetail 等）纳入桌面 Shell 的 `page-host` 承载区，按导航宽度让位，保留原有 880/900px 内容上限居中。
- **Binder 与路由**
  - `src/bindings/search.rs`、`book_detail.rs`、`subscription.rs`：宽屏选中结果/订阅源/文章只更新右栏标志或详情模型，不压入二级路由；关闭读者或返回时只清除对应右栏标志；Compact/Medium 保留原单页入栈行为。
  - `src/main.rs`（cargo fmt 后 153 行）：仍只保留数据目录准备、Host 装配、Shell 启动与 Binder 注册；新增 Shell 窗口/快捷键注册接线，无页面回调回流。
- **本批修正的关键问题**
  - `page-host` 宽度曾错误绑定 `root.width - root.x`（`root` 为 Window 导致多出侧栏宽度溢出），改为直接减去导航宽度；`SearchPage` 宽度改用 `page-host.width`。
  - 书架网格不再使用 Slint 不支持的 `GridLayout columns`，改为 Flexbox 换行与按列数计算卡片宽度。
  - `SourceEditorPanel` 标题宽度绑定环改为 `horizontal-stretch: 1`。
  - 根 `FocusScope` 包裹全部界面后修复重复 `forward-focus` 与重复几何绑定；Escape/Alt+Left 改为捕获阶段处理，实测规则编辑/书源编辑/订阅右栏/阅读浮层均能逐层关闭。
  - RulePage 窄屏隐藏列表仍占布局槽导致编辑面板掉到窗口外，改为条件渲染；`ScrollView` 补 `content-height` 后窄屏编辑表单可滚轮滚动到底部保存/取消。
  - 窗口最大化状态在显示前设置不生效，改为观察器首帧后恢复，并避免首帧把最大化记忆误写成 false。

### 11.3 验证结果

- `cargo fmt --check` 通过（`apps/reader-slice` 与工作区统一格式；具体以命令输出为准）；
- `cargo check` 通过、`cargo build` 通过；
- `cargo test --workspace`：205 项通过、0 失败（含本轮新增 `viewport_update_changes_pagination`）；
- 界面实测（Xvfb `:99`，窗口标题“星阅”，数据目录 `/tmp/xy-w1-check`，含重启复测）：
  - **1280×800（Large）**：书架 240px 展开侧栏，顶部按钮/搜索/网格无溢出；点击书进入阅读页，主导航隐藏、正文 720px 居中，`Space` 翻页正常；搜索页左结果列表 + 右空态双栏；书源页空态左列表 + 右空态，导入 `Demo` 书源成功后点击卡片在右栏打开编辑表单，`Esc` 取消后回到空态；规则中心宽屏左列表 + 右编辑/空态，新建/编辑/`Esc` 取消正常；维护页/首页/书签/导入页内容居中完整；
  - **720×520（Medium，最小窗口）**：导航切换为 80px Rails；书架 1 列宽卡完整；点击阅读进入阅读页，正文完整显示，`PageDown` 从第 2/4 屏翻到第 3/4 屏，`Ctrl+S` 显示“已保存阅读进度”提示；阅读页点击中部显示顶栏/底栏且 `Esc` 逐层隐藏后返回书架；规则中心切换为单栏，列表与整卡编辑正常，编辑表单可滚动到“保存规则/取消”按钮并正常 `Esc` 取消；
  - **960×700（Expanded）**：导航为 80px Rails，搜索页单栏正常（R-2 阶段已测）；
  - **1920×1061（XL，最大化）**：启动恢复最大化成功；侧栏 240px；书架按 4 列网格宽度计算；订阅工作区实测本地 RSS：左侧 300px 源列表 + 右侧文章列表，打开文章后形成“源 300 + 文章 360 + 阅读剩余”三栏；`Esc` 依次关闭阅读 → 清除文章列表 → 返回书架；
  - **窗口记忆**：`1024×640` 调整后 `Ctrl+W` 关闭，`window-state.conf` 写入 `width=1024/height=640/maximized=false`，重启恢复 `1024×640`；标题栏双击最大化后关闭写入 `maximized=true` 且保留常规尺寸，重启恢复最大化（`1920×1061`）；
  - **Ctrl+F**：书架按 `Ctrl+F` 进入搜索页并聚焦输入框，键入“仙逆”显示输入与光标；在规则中心按 `Ctrl+,` 打开维护页，`Alt+Left` 返回上一级正常。

### 11.4 已知边界与下一步

- Compact（`<600dp`）底部导航已按 LayoutClass 实现并保留在 `AppNavigation`，但桌面窗口最小限制为 `720×520`，无法通过桌面窗口缩放到该区间做视觉实测；按 `XY-DESIGN-005` Compact 为“窄窗口（非桌面主目标）”，后续 Windows 端无需为此放宽最小尺寸，Android 壳另行验收。
- 搜索页双栏的右栏“选中结果详情”交互依赖在线书源返回结果；当前示例源搜索无结果，本轮实测了左列表 + 右空态布局与 `Ctrl+F` 聚焦，选中结果写入右栏的实际交互待真实书源或夹具搜索结果接入后补验。
- 窗口最大化恢复通过虚拟显示器 Openbox 双击标题栏与状态文件/重启几何验证；真实 Windows 窗口管理器（DPR/多显示器/吸附）仍建议在 Windows 实机验收包中复核。
- Reader 底部工具条仍按整窗宽度分布、内容列 720px 居中；`XY-DESIGN-005` 未要求收窄底部工具条，保持纸墨阅读页现有交互。
- 下一步：按 `XY-PLAN-006` 推进 **VS-16 发现页（P0）**，随后 VS-17～VS-21；真实网络/JS 源与架构门禁按原计划推进。

### 11.5 行数变化

| 文件 | R-2e 后 | W1 后 |
|---|---:|---:|
| `src/main.rs` | 162 | 153（cargo fmt 后） |
| `ui/app.slint` | 543 | 745 |
| `ui/components/AppNavigation.slint` | — | 211 |
| `ui/components/EmptyPane.slint` | — | 41 |
| `ui/pages/BookshelfPage.slint` | — | 255 |
| `ui/pages/SourcePage.slint` | — | 413 |
| `ui/pages/RulePage.slint` | 373 | 511 |
| `ui/pages/ReaderPage.slint` | — | 690 |
| `ui/pages/SearchPage.slint` | — | 185 |
| `src/layout.rs` | — | 101 |
| `src/shell/window.rs` | — | 371 |

结论：Windows W1 桌面入口、窗口尺寸记忆、动态断点、导航形态、宽屏双栏/订阅三栏、阅读视口动态重排与桌面快捷键已落地并通过虚拟显示器实测；`XY-DESIGN-005` 桌面主目标（720 以上窗口）满足，下一阶段进入 VS-16 发现页。

## 12. 实施记录（2026-12-25，`W1-R` 整改）

**依据**：`XY-AUDIT-002 v1.0 §4`（`W1-R1`→`W1-R4`）、`XY-ARCH-008 v1.0`、`XY-DESIGN-005/006 v1.0`、`XY-ENG-002 v1.0`。  
**结论**：P0 功能正确性全部关闭；P1 除 `R2-02` 页面模型分组外关闭；P2 规范项关闭、体验建议有去向；文档口径同步。**遗留不阻断 `VS-16`**：`R2-02` 根壳仍使用扁平字段（`app.slint` 819 行冻结基线，后续只降不升）；订阅源图标卡片网格归 `VS-17`。

### 12.1 改动文件与问题 ID

| 问题 ID | 改动 | 结果 |
|---|---|---|
| `R1-01` / `R1-02` / `R2-01` | `src/navigation.rs`：13 个 `Route` + 唯一 `page_id()`、`TopDestination`、`DetailOrigin`、`RouteLayoutState` 与 `reconcile_layout_route`、`RouteStack` 前进栈；`src/shell/window.rs` 观察器按断点归一化；`ui/app.slint` 路由 5 在 `layout-class < 2` 只渲染全宽 `SubscriptionSourcesPage`；`AppNavigation`/书籍页显示名统一「设置与维护」 | 完成；`ARCH-008 §11.1` 补 Route/页面 ID/顶层临时映射表 |
| `R1-03` | `src/bindings/maintenance.rs`：书签→`Bookmarks` 真实页，阅读记录→首页，替换净化/TXT 目录/词典→`Rules` 对应 `staged_rule_kind`；`MaintenancePage` 标题改「设置与维护」 | 完成；无「后续落地」占位界面结果 |
| `R1-04` / `R2-03` | `src/shell/overlay.rs` 重写：`Confirm`/`ReaderCache`/`ReaderLog`/`BookSwitchTopMenu`/`Options`/`Groups`/`BookSwitchMain`/`ReaderSettings`/`ReaderMargin`/`ReaderMoreMenu`/`ReaderToc`，`dismiss_top()` 按 `XY-DESIGN-006 §4.7` 优先级；`bindings/reader.rs` 统一 `sync_reader_overlays`、`dismiss_top_overlay`、`reader_back`（浮层→chrome→2.5s「再按一次返回书架」）；`app.slint` 的 Space/PageUp/PageDown 加 `!reader-overlay-open`；`ReaderPage.slint` 不再本地维护开关布尔与 Esc 顺序 | 完成；`window.rs` 的 `navigate_back`/Esc 对路由 1 走 `reader-back`，离开阅读页清空栈与根 `book-switch-open` |
| `R1-05` | `src/form_state.rs`：`SourceFormBaseline`/`RuleFormBaseline`/`PendingConfirm`；`bindings/{source,rule,bookmark,confirm}.rs`：未保存切换/返回/Esc 弹「放弃修改？」，规则删除与独立书签删除确认；`ui/components/ConfirmDialog.slint`（危险操作 error 色、默认焦点取消、遮罩/Esc 取消不改数据）；阅读抽屉移除书签保持直接移除 | 完成；`source/rule` 保存成功或放弃后清基线 |
| `R1-06` | `bindings/reader.rs::leave_reader_session`：保存 + `finish_session`，失败文本写入目标页错误条但不阻断；阅读页→设置与维护、书源管理、打开其他书/规则/首页等入口先收尾；`window.rs` 关窗走 `on_app_background`/`finish_session` | 完成；`crates/xy-reader-host/tests/f_home_statistics.rs` 新增 `leaving_reader_on_app_background_ends_session_before_idle_time` 通过 |
| `R1-07` | `RouteStack` forward 栈（`back` 入栈、`take_forward` 恢复、`forward_snapshot/restore_forward` 保留剩余前进项）；`window.rs` `navigate_forward` 恢复 Reader/BookDetail/Search/订阅等；`window-state.conf` 扩展 `route,book_id,detail_key,detail_book_id,detail_origin,sub_source_id,sub_article_id`，`bindings/restore.rs` 启动恢复、失效回落书架并提示；Backspace 冒泡返回、Alt+Right 前进、Ctrl+F 聚焦当前页搜索/过滤（书架 `shelf_focus_tick`、搜索 `search_focus_tick`）、Ctrl+, 映射 `Maintenance` 并显示「设置与维护」 | 完成；已实测重启恢复 `route=11` 设置与维护页 |
| `R2-02` | `ui/theme.slint` 增加纯函数阅读主题映射，`app.slint`/`ReaderPage.slint` 删除 `#F7F4EE` 等硬编码；`BookshelfPage` 移除重复顶部「设置与维护」按钮（主导航保留）；`tools/ui_gate.py` 冻结 `app.slint ≤ 820` 行 | **部分完成**：页面状态仍为扁平属性、未按 `PageUiState` 结构体分组；`app.slint` 现 819 行（较整改前 745 行增长，主要来自统一确认框投影与焦点 tick），已冻结只降不升，留待后续页面拆分 |
| `R2-04` | `apps/reader-slice/Cargo.toml` 移除 `xy-reader-platform`、`xy-text`；`xy-reader-platform` 导出 `EdgeInsets`；`xy-reader-host` 新增 `open_with_viewport(db,cache,source,device,width,height)` 内部构造 `LayoutOptions`；`src/layout.rs` 只保留数值 `reader_viewport_size` | 完成；门禁确认无 `xy_reader_platform`/`xy_text` 直接引用 |
| `R2-05` | `crates/xy-reader-core/src/source/rule.rs` 新增 `parse_rule_sort_order`/`parse_rule_timeout_ms`（>0）并补测试，`source/mod.rs`、`lib.rs` 导出；`bindings/rule.rs` 改调 Core 校验并显式处理启停 `Result`；`bookshelf.rs` 分组失败保留旧分组并返回错误；`search.rs` 新搜索清右栏；`let _ = changed` 改 `_changed`；`tools/ui_gate.py` 阻断 `src/bindings` 出现 `let _ =` | 完成；`let _ =` 在 `src/bindings` 为空 |
| `R2-06` | `src/navigation.rs` 补 `stack_forward_preserves_remaining_targets` 等单测；`src/layout.rs` 覆盖 599/600/839/840/1199/1200/1599/1600；`src/shell/overlay.rs` 补层级顺序、Confirm 最高、去重单测；新增 `tools/ui_gate.py` 并在 `XY-ENG-002` 登记 | 完成；切片 12 项单测通过、`ui_gate.py` 0 errors |
| `R3-01` | `BookshelfPage`（含右键菜单/卡片）、`SearchPage`、`SourcePage`、`RulePage`、`BookmarksPage`、`HomePage`、`SubscriptionSourcesPage`、`SubscriptionArticlesPage` 列表项补 `accessible-role: button`、`accessible-label`、`FocusScope`（`focus-on-click` + Tab）、`Space/Return` 激活与 `has-focus` 焦点环；`ConfirmDialog` 默认焦点取消 | 基本完成；未抽独立 `ActionSurface.slint` 共享组件（按页内同一模式复用），后续拆分页面时可提取 |
| `R3-02` | `ReaderPage.slint`：顶栏去掉重复书名，第三行 `章节名 · 来源名 · URL`（无链接显示「无链接」）；三点菜单分隔线移到「离线缓存」之后；目录抽屉右缘拖动宽度（默认 `min(340,width×0.86)`，范围 `280–min(480,width×0.6)`，关闭重置）；设置面板主题/翻页选中态与 `●`，滑动/覆盖翻页位移差异；「滚动」显示「滚动 · 暂不可用」并禁用；换源弹层高度 `min(height-32px, ...)`；对话框宽度与焦点 | 完成；抽屉拖动范围与滚动禁用口径已写入 `DESIGN-006 §7` 与实现记录 |
| `R3-03` | `ImportPage.slint` 外层加 `ScrollView`，内容区最小高度 640px，720×520 提示条出现时可滚到底部按钮 | 完成 |
| `R3-04` | `BookshelfPage` 右键菜单补「查看详情」（`on_open_shelf_detail` → `load_detail_for_book`+`routes.replace_all([Shelf,BookDetail])`）；`BookDetailPage` 失败态独立显示错误原因+重试按钮（`detail_failed`/`detail_error_text`/`retry-detail`），加载中与失败互斥；订阅源卡片网格登记→VS-17 | 规范项完成；体验建议网格归 VS-17 |
| `R1-07` / `R2-01` 接线 | `src/main.rs`（174 行）初始化 `layout_class`/`detail_origin`/`search_detail`/`sub_has_*`/`overlays`/`pending_confirm` 等，安装 `install_confirm_callbacks`、新 `install_shortcut_handlers(state,window)`、启动 `restore_navigation`+`sync_route_projection`+`sync_reader_overlays` | 完成 |
| `W1-R4` | 本记录、`XY-AUDIT-002 §8`、`ARCH-008 §11.1`、`DESIGN-006 §7`、`XY-PLAN-006`、`XY-ENG-002`、`README.md`、`00-项目文档总索引.md` v4.25 | 完成 |

### 12.2 验证命令与结果（2026-12-25）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all --check`（根）与 `cargo fmt --check`（`apps/reader-slice`） | 通过 |
| `cargo test --workspace` | **207 passed, 0 failed**（含本轮新增 Core 2 项与 Host 1 项） |
| `cargo test -p xy-reader-core -p xy-reader-data -p xy-reader-platform -p xy-reader-feature -p xy-reader-host` | **69 passed, 0 failed**（新基线 5 crate 口径） |
| `cd apps/reader-slice && cargo test` | **12 passed, 0 failed** |
| `cd apps/reader-slice && cargo check && cargo build` | 通过，0 warning |
| `python3 tools/ui_gate.py` | `app.slint=819 行；errors=0 warnings=0` |

### 12.3 界面实测（Xvfb `:99` + openbox，数据目录 `/tmp/xy-w1-r-check`）

| 尺寸/路径 | 实测结果 | 截图（`docs/test/evidence/w1-r/`） |
|---|---|---|
| 720×520 订阅主页 | 单栏全宽源列表+添加表单，无右侧 EmptyPane/横向裁切 | `720-sub.png` |
| 720×520 阅读页 | 正文完整、单屏 1/4 25%，无重复书名顶栏；Esc 第一次提示「再按一次返回书架」，2.5s 内第二次回书架 | `720-reader.png`、`720-reader-escape.png`、`720-back-shelf.png` |
| 720×520 设置与维护 | 标题「设置与维护」、ScrollView 可滚动到「功能入口」；重启后恢复该页 | `720-maintenance.png`、`720-restart-maintenance.png` |
| 960×700 Expanded | Rail 侧栏，书架 2 列网格、搜索框/工具按钮无溢出 | `960-shelf.png` |
| 1280×800 Large | 侧栏展开/2 列网格；窗口几何正常 | `1280-shelf.png` |
| 1919×1060（1920×1060 最大化区） | 240px 侧栏、4 列网格宽度、无溢出 | `1920-shelf.png` |
| 关闭保存+重启 | `window-state.conf` 写 `width=720 height=520 route=11 book_id=…`，重启恢复设置与维护页 | 由 `720-restart-maintenance.png` 佐证 |

> 说明：本轮虚拟显示器截图覆盖所有布局类回归；`Alt+Right` 前进、未保存清理与 `ImportPage` 滚动为代码路径+静态/单测校验，完整鼠标点击验收继续随 `VS-16+` 回归执行。桌面 Compact（<600）受最小窗口 720×520 限制未实测，同 `§11.4`。

### 12.4 剩余风险与后续

1. **`R2-02` 根壳页面模型分组未做**：`app.slint` 仍保留扁平的页面属性/回调集合，819 行已设门禁冻结；后续 `VS-16+` 触及页面时按页抽组件/结构体，只降不升。
2. **订阅源图标卡片网格**：当前列表形态为临时过渡，归 `VS-17` 视觉收口（已写入 `DESIGN-006 §7`）。
3. **共享组件抽取**：列表焦点/键盘/读屏模式目前在各页面内复制，后续可抽 `ActionSurface.slint` 统一；未改变当前可用性。
4. **后端缺口**：换源校验/选项/分组、缓存统计/逐章缓存/重新分段、阅读日志、书签页号映射、整章连续滚动仍按 `DESIGN-006 §7` 缺口处理，不伪造能力。

> 2026-12-25 VS-16 补充：新增 `DiscoverPage`/`ExploreBooksPage`/`explore_ui.slint` 后，`ui/app.slint` 仍为 **819 行**（只降不升，冻结上限 819），`tools/ui_gate.py` 通过；`ExploreUi` 全局与模型结构体由 `app.slint` 显式导出以保持 Rust Binder 可见。
>
> 2026-12-25 VS-17 补充：**`R2-02` 已完成**。`ui/app.slint` 819 → **623 行**，页面属性/回调拆入 `ui/page_ui.slint`（350 行，9 个 exported globals：`ShelfUi/SearchUi/ReaderUi/SubscriptionUi/HomeUi/BookmarkUi/RuleUi/MaintenanceUi/ConfirmUi`，167 属性/135 回调），根窗口仅保留 6 个壳属性/6 个壳回调，`src/ui_model.rs` 经 `WindowUiExt` 转发访问；`tools/ui_gate.py` 冻结上限降至 **760**（实测 623，errors=0 warnings=0）；新增 `BookGroupsPage.slint` 与书架 S17/分组/信息/换源属性均在 `ShelfUi` 分组内。`docs/test/evidence/w1-r/` 中 `R2-02` 遗留项与订阅源网格遗留均已在 VS-17 关闭，详见 `XY-IMPL-022 §2/§6`。

---

## 13. VS-18 补充（2026-12-25）

- `ui/app.slint` 623 → **630 行**（仅维护页块接线缓存概览新属性/回调；根壳仍为 6 个壳属性/6 个壳回调；上限 760 未变）。
- `ui/page_ui.slint` 的 `MaintenanceUi` 由 7 属性/8 回调扩为 **12 属性/11 回调**（新增 `maintenance-cache-rows/summary/message/error/has-overview/empty` 与 `refresh-cache/request-clear-cache/request-clear-all-cache`；保留 `clear-chapter-cache` 供阅读页离线缓存弹层使用，仍由 `bindings/maintenance.rs` 接线）。
- `ui/pages/MaintenancePage.slint` 扩为 398 行：新增 `CacheKindRow` 结构体、缓存概览卡、条件渲染的分 kind 明细与空/错/成功态；`ui/pages/ReaderPage.slint` 仅更新离线缓存弹层说明文案；未新增页面文件、未新增 Route。
- `src/bindings/maintenance.rs` 扩为 405 行；新增缓存概览投影与清理确认/失败处理；`tools/ui_gate.py` 结果：`app.slint=630 行；errors=0 warnings=0`。详见 `XY-IMPL-023`。

---

## 14. VS-19 补充（2026-12-25）

- `ui/app.slint` 630 → **648 行**（根新增 `theme-dark` / `font-scale` 注入属性并 `changed` 回调同步到 `Theme` 全局；根壳由 6 壳属性/6 壳回调变为 **8 属性/6 回调**；冻结上限 760 未变）。
- `ui/page_ui.slint` 现为 **371 行**；`MaintenanceUi` 由 12 属性/11 回调扩为 **18 属性/15 回调**（新增 `maintenance-appearance-theme-mode/font-scale/show-covers/density/error/effective-text` 6 属性与 `set-maintenance-appearance-theme-mode/font-scale/show-covers/density` 4 回调）；`ShelfUi` 现为 **34 属性/33 回调**（其中新增 `shelf-show-covers`/`shelf-density` 2 属性，`ShelfBookItem` 增 `cover-url` 与 `cover-image: image`）；未新增 global 或 Route。
- `ui/theme.slint` 扩为 81 行：`Theme` 为可注入全局（`theme-dark`/`font-scale`），浅/深语义色、overlay/shadow 与 14 个 `font-*` 缩放 token；`ui/pages/MaintenancePage.slint` 扩为 536 行（顶部临时 E2「应用外观」区块，`horizontal-stretch: 1` 避开 binding loop）；`ui/pages/BookshelfPage.slint` 扩为 622 行（封面/密度/显式 `card-height`）；`ui/pages/ReaderPage.slint` 仅壳层字号改 `Theme.font-*`，正文仍用 `page-font-size`。
- 新增 `src/bindings/appearance.rs`（159 行），`src/bindings/bookshelf.rs`（1121 行）新增本地封面 `Image` 加载与 `cover_url/cover_image` 投影，`src/bindings/maintenance.rs`（412 行）在打开维护页/恢复备份后重投影外观；`tools/ui_gate.py` 新增规则 6（除 `theme.slint` 外禁止硬编码颜色与字号字面量），运行结果：`app.slint=648 行；errors=0 warnings=0`。详见 `XY-IMPL-024`。

---

## 15. VS-20 补充（2026-12-25）

- `ui/app.slint` 648 → **660 行**（仅首页属性/回调接线：`home-stale/home-today/home-goal-*` 与目标编辑/保存/清除/去发现回调；根壳仍为 8 属性/6 回调；冻结上限 760 未变）。
- `ui/page_ui.slint` 现为 **383 行**；`HomeUi` 由 6 属性/7 回调扩为 **13 属性/12 回调**（新增 `home-stale`、`home-today`、`home-goal-summary`、`home-goal-progress`、`home-goal-editing`、`home-goal-input-minutes/words` 与 `open-home-goal-editor/cancel-home-goal-editor/save-home-goal/clear-home-goal/open-home-discover`）；未新增 global 或 Route。
- `ui/pages/HomePage.slint` 由 231 行扩为 **427 行**：顶部「今日阅读目标」卡片（今日时长/字数、目标摘要/进度、内联分钟/字数表单+保存/清除；未设目标显示「未设置目标」）、最近阅读空态「去发现」按钮、错误条 stale 文案；卡片 closed 146px / editing 184px。
- `src/bindings/home.rs` 增至 **402 行**（目标状态投影、`source_label` 按 `active_source_key` 查找、打开首页/刷新前调用 `ensure_local_date_summaries()`、`open_home_book` 失败写错误且不改路由并避免重复「打开书籍失败」前缀）；`src/ui_model.rs` 2855 行补齐 `WindowUiExt` 属性与 4 个目标回调转发；未新增页面文件、未新增 Route。
- `tools/ui_gate.py` 结果：`app.slint=660 行；errors=0 warnings=0`。详情、测试与 15 张证据见 `XY-IMPL-025`。

---

## 16. VS-21 补充（2026-12-25）

- `ui/app.slint` 660 → **686 行**（仅阅读页属性/回调接线：`reader-cells`、选区 9 属性、`reader-dictionary-open` 与词典 8 属性，以及 7 个新回调；根壳仍为 8 属性/6 回调；冻结上限 760 未变）；导出 `ReaderCharCell` 结构体供 `ReaderUi` 使用。
- `ui/page_ui.slint` 现为 **409 行**；`ReaderUi` 由 43 属性/33 回调扩为 **62 属性/40 回调**（新增 `reader-cells [ReaderCharCell]`、选区 `active/start/end/text/rect-x/y/w/h`、`reader-dictionary-open`、词典 `query/status/title/definition/rule-name/source/error-text/attempted-text` 与 `reader-long-press(length,length)`、`reader-select-extend(length,length)`、`reader-clear-selection`、`reader-copy-done`、`reader-lookup-selection`、`reader-dictionary-close`、`reader-dictionary-retry`）；未新增 global 或 Route。
- 新增 `ui/components/ReaderText.slint`（**289 行**）：逐字符单元格渲染正文（保留章标题占位 `title-height = show-title ? page-font-size + 30px : 0`），高亮选区、450ms 长按/7px 移动取消、拖动扩选、左右/中三区点击与选区外清除；候选 A 操作条 152×44、圆角 14、`复制`/`查词` 各 68×36 并支持 Tab 聚焦与 Enter/Space；`复制` 经隐藏只读 `copy-buffer` 的 `select-all()`+`copy()` 写系统剪贴板并回调 `copy-done`。
- 新增 `ui/components/ReaderDictionarySheet.slint`（**320 行**）：全窗遮罩 + 底部面板；`status` 取值 `idle/loading/hit/nomatch/no-rules/failed`；宽 `compact ? width : narrow ? width-24 : min(720, width-64)`、底距 16/12/0、最大高 `height-32/24`、`height = min(sheet-max-height, content.preferred-height)`；`narrow`（641–760）显示顶部 4px 拖动条；命中显示徽标/词头/释义/「规则：X · 来源：Y」，未命中显示标题 + 已尝试规则数，失败显示「规则失败」徽标 +「查词失败」+ 失败规则名/原因 + 重试/关闭，无规则显示「未配置启用的词典规则」；底部固定说明与「Esc 关闭」，标题关闭/底部关闭/重试均可聚焦。
- `ui/pages/ReaderPage.slint` 增至 **757 行**：导入并嵌入 `ReaderText`/`ReaderDictionarySheet`，原 `ScrollView + Text` 正文与全屏左右/中点击 TouchArea 移除（改由 `ReaderText` 内部处理），选区态新增下层全屏空白 TouchArea 点击清选区；原三点菜单 6 项与底栏按钮未改。
- `ui/theme.slint` 81 → **91 行**：新增 `reader-selection-bg(theme)`、`reader-bar-bg(theme)`、`reader-bar-fg(theme)` 三个主题 token；`ReaderText`/`ReaderDictionarySheet` 全部经 `Theme.*` 取色。
- 新增 `src/reader_text.rs`（**188 行**）：`ReaderTextLayout::build(text,width,font_size,line_height)`（宽度下限 40px；CJK 宽=font_size、ASCII 0.56/0.62、空格 0.38、`\n` 换行）与 `cell_at`/`selection_text`（字符索引半开区间）/`selection_rect` 命中与包围盒；3 项单测。
- `src/shell/overlay.rs`（176 行）新增 `Overlay::ReaderDictionary` 并登记 `dismiss_priority=7`（Settings=6 与 More=8 之间），2 项单测锁定；`src/app_state.rs` 64 行新增 `reader_text_layout`/`reader_selection`/`reader_selection_anchor`；`src/bindings/reader.rs` 增至 **1024 行**（重建 `ReaderCharCell` 模型、选区/词典投影、长按/拖选/清除/复制/查词/关闭/重试回调、`sync_reader_overlays` 词典打开时保留选区而离开阅读清空），`src/bindings/settings.rs` 在提交设置后重建正文布局；`src/ui_model.rs` 3021 行补齐 `WindowUiExt` 新属性/回调转发；`src/main.rs` 16 行。
- `tools/ui_gate.py` 结果：`app.slint=686 行；errors=0 warnings=0`。详情、测试与 18 张证据见 `XY-IMPL-026`。

## 后续口径同步（2026-12-28，P5-B1，`XY-PLAN-021 §12`）

- 阅读菜单补齐最新整合原型“替换净化”项（GAP-034）：`ReaderPage` 新增 `replace-rule-count` 属性与 `purify-replace-rules` 回调，`page_ui.slint`/`app.slint` 接线；处理逻辑拆到 `bindings/reader_purify.rs`；编辑规则字段标签与规则页信息架构（GAP-028/029）留待专门原型对齐批次，未在本批擅自删改字段。
