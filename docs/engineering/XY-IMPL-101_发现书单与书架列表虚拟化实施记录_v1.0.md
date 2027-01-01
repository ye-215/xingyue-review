# XY-IMPL-101：发现书单与书架列表按行虚拟化实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-101 |
| 日期 | 2027-01-01 |
| 状态 | **已实施 · GitHub CI 通过 · Linux 构建与 GUI 实测通过（Windows 真机待验；性能阈值待实测冻结）** |
| 依据 | `XY-SPEC-003 v2.3 §2.13.4 补充`、`XY-PLAN-035 §4.3/§5.2/§6`、`XY-PLAN-036`、`XY-DESIGN-005 §10.3/§10.4/§12.4/§12.6`、`XY-ARCH-008 §11.1`、`XY-ARCH-011 §6`、`XY-ENG-001/002` |
| 提交 | `ad80af3`（虚拟化实施）、`c7b0ecb`（修正 `row_grid` 单测期望，修复 CI #126） |
| 构建 | GitHub Actions `ci` #127（run `53112540829`，commit `c7b0ecb`）success；`linux-build` run `53113826795`（标签 `build-linux-xy035-20270101`）success |

## 1. 实现范围

按用户 2027-01-01 拍板“旧平铺 `books` 直接替换为行模型（不保留兼容期）、其余按建议、性能优先”完成以下实现：

1. **Slint 契约（`XY-SPEC-003 v2.3`）**
   - `ExploreUi.books` → `book-rows: [ExploreBookRow]` + `books-count` + `books-columns` + `grid-view` + `toggle-books-view()`；新增 `ExploreBookRow { row-index: int, items: [ExploreBookItem] }`。
   - `ShelfUi.books` → `shelf-book-rows: [ShelfBookRow]` + `shelf-book-count` + `shelf-book-columns`；新增 `ShelfBookRow { row-index: int, items: [ShelfBookItem] }`。
   - `ExploreBookItem` / `ShelfBookItem` 字段保持不变；未新增 Route/Overlay/global/schema/依赖。
2. **Binder 行模型与列数唯一来源**
   - 新增 `bindings/row_grid.rs`（161 行）：按窗口逻辑宽度、`layout_class`、视图模式与路由计算列数——书架卡片/列表、发现宽屏右栏网格/列表、窄屏书单页网格/列表；含 2 项纯函数单测。
   - 新增 `bindings/row_layout.rs`（40 行）：窗口尺寸变化时若列数跨断点，按当前路由重投影书架或发现行模型。
   - 新增 `bindings/bookshelf/bookshelf_rows.rs`（43 行）：把书架投影结果按列数折叠为 `ShelfBookRow` 行模型。
   - `AppState` 增 `explore_grid_view` 与 `ExploreProjectionCache.books_columns`；`books_model` 类型改为 `ModelRc<ExploreBookRow>`；`ui_model.rs` 移除旧 `set_books/get_books` 平铺接口。
3. **发现页行级投影（`bindings/explore/book_models.rs`）**
   - `update_books_ui` 重写为行级增量：列数变化或非前缀追加时重建行模型；可追加时只重建受影响行（前缀签名变化行、旧末行可能未满）并 `set_row_data`/`push`；封面 token 仍纳入行签名，封面到达通过 `apply_explore_state` 走行级更新。
   - 新增 `on_toggle_books_view`：`bindings/explore/callbacks.rs` 与 `spawn.rs` 接线，翻转 `explore_grid_view` 后重投影；`begin_source_selection` 复位 `explore_grid_view=false`。
4. **书架投影与封面行级更新（`bindings/bookshelf.rs`、`bindings/cover_surface.rs`）**
   - `refresh_shelf_view` 改为 `set_shelf_rows` 整表构建嵌套 `VecModel<ShelfBookRow>`（每行内 `VecModel<ShelfBookItem>`）。
   - 封面到达时 `cover_surface.rs` 下转 `VecModel<ShelfBookRow>` → 行内 `row.items` 的 `VecModel<ShelfBookItem>` 逐项 `set_row_data`，不再整表 `set_books`；不可下转时回退 `refresh_shelf_view`。
5. **Slint 页面（仅可见行）**
   - `BookshelfPage.slint`：改为卡片/列表两个条件 `ListView`；卡片行项高 = `cover-height + 78px + fontScaleGrow + 12px`，列表行项高 = `68px + fontScaleGrow + 8px`；行内 `ShelfBookCard` 用 `col` 定位。
   - `DiscoverPanels.slint::DiscoverDetailPane`：改为 `ListView` 列表/网格两分支；错误/空态/「加载更多」移出滚动区，固定在列表上方/下方。
   - `ExploreBooksPage.slint`：窄屏整页书单同样改两个条件 `ListView`。
   - `DiscoverPage.slint`、`DiscoverRoute.slint`、`app.slint`、`page_ui.slint`、`explore_ui.slint` 接线 `book-rows/books-count/books-columns/grid-view/toggle-books-view` 与书架行模型属性；`app.slint` 保持 `760` 行（冻结上限，warnings=1 提示已达上限）。
6. **生命周期与断点/外观联动**
   - `shell/window.rs`：窗口 `size_changed || layout_changed` 时调用 `refresh_virtual_rows_on_resize`，仅在计算列数与当前全局列数不同时重建行模型。
   - `bindings/appearance.rs`：外观切换后若当前在书架路由则 `refresh_shelf_view`（卡片/列表切换改变列数）。
   - `main.rs`：启动时按窗口逻辑宽度、`layout_class`、`show_covers` 计算列数并设置书架行模型。

## 2. 门禁与测试

- `python3 tools/engine_gate.py`：`errors=0 warnings=0`（成员 15 / 目标 crate 11/11；新增文件均 ≤400 行；`app.slint=760` 未突破门禁）。
- `python3 tools/ui_gate.py`：`app.slint=760`，`errors=0 warnings=1`（仅提示已达冻结上限 760；无硬编码颜色/字号）。
- `git diff --check`：通过；`cargo fmt --manifest-path apps/reader-desktop/Cargo.toml`：通过；`CARGO_BUILD_JOBS=1 cargo check --offline --tests --manifest-path apps/reader-desktop/Cargo.toml`：通过（含 Slint 编译）。
- **实现中修正**：`book_models.rs` 空态清理条件 `books_row_sigs.is_empty()` 修正为 `!is_empty()`，避免无书时每次重复置空模型。
- **CI #126 失败与修复**：`bindings::row_grid::tests::explore_columns_respect_route_and_view_mode` 断言错误——1050 宽发现右栏 `630px` 按断点应为列表 **2 列**（`≥426`），测试误写 1 列；`c7b0ecb` 修正期望与注释后，CI #127 全部步骤通过（fmt、桌面壳 build/test、`xy-doctor`、UI 门禁、引擎门禁、基准冒烟等）。
- **Linux 构建**：标签 `build-linux-xy035-20270101` 触发 run `53113826795` success；下载产物与 `VERSION.txt`/`SHA256.txt` 核对一致：
  - commit `c7b0ecb3a2e668b7641be6e878cd6c53db3f7631`；二进制 54 MB，SHA-256 `8fe187b8792fda4b9658b5da2bcdf4e8771e5729caa4591ed9c915db04ec7ba7`；
  - tar.gz 21 MB，SHA-256 `e9702ed11aede4a1a6058c10cd022c6509b6fee3f8ebff53540cdc4da5b2c9cc`。

## 3. Linux GUI 实测

- **环境与夹具**：Xvfb `:99`（屏幕 1920×1080），应用窗口 `1050×660`（窗口管理器最小宽 `720×660`），`SLINT_BACKEND=winit-software`，隔离数据根 `/tmp/xy-p2-data`（不提交真实书源）。书架：原始「星阅示例书」+ 121 本合成书 = 122 本；发现：本地回环 HTTP 测试源 `127.0.0.1:18091`，每页 20 条、共 120 条。详见 `docs/test/evidence/linux-gui-20270101-xy035-virt/00-测试说明.md`。
- **书架卡片（`1050×660`）**：
  - 启动即显示 6 列卡片，计数「全部 122」；
  - 滚轮滚动到中段，可见 067～056，行之间无空白、无重叠、无错位；
  - 滚到底部，末行显示 001 与「星阅示例书」两本（20 整行 ×6 + 末行 2），全部 122 本可达。
- **书架列表（关闭「书架显示封面」）**：
  - 在「读 → 外观 → 书架显示封面」关闭后返回书架，立即切为 3 列列表（`1050×660` 内容宽 918px 断点），122 本滚动到底部正常；
  - 窗口缩到 `720×660` 时按断点重投影为 2 列，滚动位置保持在中段（约 051～040），窗口恢复到 `1050×660` 回到 3 列且不崩溃。
- **发现页宽屏（`1050×660` 右栏 630px）**：
  - 选中本地源后默认列表 2 列，首 20 条正常显示，滚动区下方固定「加载更多」；
  - 点击「加载更多」请求 `page=2` 并追加到 40 条，继续滚动可见 029～040，滚动过程无重复行、不跳回顶部；
  - 点击视图切换进入网格 4 列（001～004 首行），滚动到底部可见 037～040；网格状态下重新点击左侧书源行，恢复为列表（`grid-view` 复位）。
- **发现书单窄屏整页（窗口 `720×660`）**：
  - 点击分类进入书单页，默认列表固定 1 列，滚动区下方固定「加载更多」；
  - 点击视图切换为网格 4 列（`720-32=688px` 断点），滚到底部可见 037～040（共享已加载的 40 条状态）。
- **日志**：应用日志无 panic/报错，仅一条系统 xdg-desktop-settings 警告；本地 HTTP 服务 3 次请求均返回 200；进程全程未退出。
- **截图证据**：`docs/test/evidence/linux-gui-20270101-xy035-virt/` 共 14 张截图 + `00-测试说明.md`（列表见该说明）。

## 4. 约束核对

- **架构/UI 契约**：列数由 Binder 计算、行/列模型只从 Rust 向下注入，Slint 仅用 `ListView` 渲染可见行；未在 Slint 侧恢复列数计算或平铺模型；未改 Route/Overlay/global/schema/依赖/门禁规则。
- **视觉参数**：截图与 `XY-DESIGN-005 §10.3/§12.4` 既有列数/行高/间距口径一致（书架 1050 卡片 6 列、列表 3 列；发现宽屏 1050 列表 2 列、网格 4 列；窄屏 720 列表 1 列、网格 4 列）；行距通过行项高内留白保留。
- **文档边界**：未改 `XY-PLAN-034`（视觉参数不变）、未改 `XY-ARCH-011`（性能阈值未实测，不写达标）；`XY-PLAN-035`、`XY-PLAN-036` 与总索引 v6.46 已回写本轮实施状态。

## 5. 未验项与边界

- **Windows 真机待验**：本轮仅在 Linux 虚拟显示（软件渲染）实测；Windows 字体回退/DPI/窗口缩放、WebView2 及其它平台差异未验，需用户 Windows 真机复验。
- **性能阈值未实测冻结**：未采集虚拟化后帧耗时/滚动 P50/P95/主线程单次事件处理耗时，不宣称达到 `XY-ARCH-011 §6` 16ms 目标；阈值需后续埋点实测后冻结。
- **封面到达行级更新未在 GUI 直接触发**：合成书源未配置封面图，书架/发现封面异步到达时的嵌套 `VecModel` 行级 `set_row_data` 路径仅有代码与编译检查，无真实封面到达截图证据。
- **真实书源未回归**：本轮仅用本地回环合成源验证 20→40 条分页与规则解析，未用真实外网书源回归；真实书源 100+ 条、快速连续加载更多与取消场景未压测。
- 最小窗口受窗口管理器限制为 `720×660`，`520×660` 及更窄断点未在本轮 GUI 实测（纯函数单测覆盖 520 宽度列数）。
