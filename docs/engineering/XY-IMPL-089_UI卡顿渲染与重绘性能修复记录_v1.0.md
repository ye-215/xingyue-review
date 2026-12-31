# XY-IMPL-089：UI 卡顿渲染与重绘性能修复记录 v1.0

- 日期：2026-12-31
- 范围：排查用户反馈的桌面端「UI 界面操作卡顿」，重点检查阅读页渲染器、重绘触发链路与高频 UI 事件开销；修复 `LINUX-010`、`LINUX-011`、`LINUX-012`
- 依据：`XY-ARCH-005 v1.2`（主路径边界与模块职责）、`XY-ARCH-008 v1.0 §5.2`（Slint 只做属性/回调/纯展示）、`XY-ARCH-011 v1.2`（非功能与性能约束）、`XY-ARCH-013`（桌面壳与渲染边界）、`XY-DESIGN-006 v1.0`（纸墨阅读界面规范）、`XY-SPEC-004`（功能验收清单）、`XY-PLAN-020 §3`（文档规范）
- 状态：源码与文档已实施，`cargo check --offline` 通过；等待 GitHub Actions 新 Linux 构建进行运行时复验（本轮不在本地链接构建）

## 1. 排查结论

### 1.1 运行时基线（修复前 `build-linux-014` 同级旧产物）

环境：Xvfb `:105` 1280×800 逻辑桌面 + `openbox` + `LIBGL_ALWAYS_SOFTWARE=1`（llvmpipe 软件 GL）+ 隔离数据目录 `/tmp/xyperf/data` + `XINGYUE_DESKTOP_SEED_SAMPLE=1`，日志使用 `SLINT_DEBUG_PERFORMANCE=refresh_lazy,console`。该环境 CPU 绝对值高于带 GPU 的 Windows 真机，但同一环境下前后对比可反映重绘/重排次数与相对开销。

| 场景 | 实测结果（旧构建） | 判断 |
|---|---|---|
| 书架空闲 10s | `average frames per second: 0`，进程 `top` 0.0% | 没有常驻连续重绘；`install_task_polling` 的 16ms 轮询在空闲时不触发重绘，不是根因 |
| 鼠标反复移入/移出书架卡片 30 轮 | CPU 111 ticks≈1.11s、约 60 帧（软件 GL 约 18ms/帧）；空白区 30 轮仅 5 ticks、0 帧 | hover 状态与阴影项变化导致整窗重绘（femtovg 无局部脏区），但原型要求 hover 阴影，未做视觉改动 |
| 分页阅读连续翻页 | 约 5 ticks/次（约 50ms CPU 累积）、约 2 帧/次，缓存页命中 | 分页路径本身较快 |
| 滚动模式 20 次滚轮事件（间隔 50ms） | CPU 61 ticks≈0.61s、约 16 帧（按秒 2/7/6/1 帧） | 滚动路径明显重于分页：每事件同步整视口合成/整帧上传 |
| 排版设置拖动「行间距」滑块约 26 个 pointer move | **CPU 187 ticks≈1.87s**（每移动事件约 70ms CPU） | **最强卡顿根因**：每个 pointer move 触发全章重排+SQLite 保存+页图/滚动重建+整窗重绘 |

补充校准：曾用 `SLINT_DEBUG_PERFORMANCE=refresh_full_speed` 看到约 62fps / 93.5% CPU，这是 Slint 调试模式强制全速重绘，不是应用缺陷；不能据此判定常驻重绘。

### 1.2 源码审计出的问题链

1. **阅读设置滑块每像素同步全量重排（`LINUX-010`）**：`ReaderLayoutSettings.slint::LayoutSliderRow` 的 `TouchArea.moved` 在按住时持续调用 `changed(step)`；`settings.rs::on_set_letter_spacing/on_set_line_height/on_set_paragraph_spacing` → `run_settings_action` → `ReaderSettingsFeature` 保存 SQLite → `commit_settings` → `Host::sync_reader_settings` → `ReaderFeature::apply_settings` → `reflow_loaded` 整章 Parley 重排 + `rebuild_reader_page`/`rebuild_scroll_reader_page` 页图/滚动重建 + `sync_font_catalog`。即使 step 未变化，每个 move 也会重复执行整条链路。
2. **滚动模式高频事件逐次同步合成与上传（`LINUX-011`）**：`ReaderText.slint` 的 `scroll-event` 和拖动 `moved` 每个事件调用 `scroll-by` → `scroll_reader_by`/`scroll_reader_to_y` 立即 `render_scroll_from_state` → `render_scroll_viewport`（整视口背景填充、瓦片拷贝与合成）→ `apply_rendered_frame`（整帧 RGBA 拷贝并上传为 Slint Image）→ 重新投影 chrome/选区；同时 `reader.scrollbar` 每个 pointer move 触发 `scroll_reader_to_ratio`，原实现 `save_now=true` 每个 move 都写 SQLite。
3. **逐字 Slint 矩形常驻实例化 + 每帧重建字符模型（`LINUX-012`）**：`ReaderText.slint` 用 `for cell in root.cells : Rectangle` 为整页/视口每个字符创建 Slint 项，即使 `selection-active=false` 也全部存在；`reader_spread.rs::slint_frame_for` 每帧调用 `geometry.to_slint_cells()` 并新建 `VecModel`，`apply_rendered_frame_side` 总是写 `reader_cells`/`reader_cells_right`；`render_scroll_from_state` 与 `rebuild_reader_page` 还在投影前深拷贝整页/视口 `ReaderPageGeometry`（含每字符 String）。
4. **发现页/分类菜单 30ms 常驻聚焦定时器（`LINUX-012` 附带项）**：`DiscoverPage.slint` 书源菜单 `Timer { interval: 30ms; running: true; triggered => source-menu-scope.focus(); }` 与 `DiscoverPanels.slint` 分类面板 30ms 定时器在菜单打开期间每秒 33 次重复聚焦，与 `SearchPage.slint` 的一次性 `focus-pending` 模式不一致。

## 2. 修复明细

### 2.1 LINUX-010：排版设置滑块改为本地跟手、松手单次提交

- 级别/关联：P1，阅读设置→排版子页（字间距/行间距/段落间距）。
- 修复（遵守 `XY-ARCH-008 §5.2`：Slint 仅交互展示与回调，重排/保存仍在 Binder）：
  - `apps/reader-desktop/ui/components/ReaderLayoutSettings.slint::LayoutSliderRow` 增加本地 `shown-step` 与 `sliding`：`pointer-event` 的 down/move 只更新本地 `shown-step`（滑块与轨道立即跟手）；仅 pointer up 时若 `shown-step != step` 才调用一次 `changed(shown-step)`。`changed step` 在 Binder 回写真实 step（含重置/回滚）时同步 `shown-step`。键盘方向键/Home/End 按次提交。
  - 未改 Binder 设置语义、未改 SQLite schema、未新增依赖；拖动过程不再产生任何整章重排、落库或页图重建。
- 预期效果：拖动 26 步由 26 次全章重排+26 次写库降为 0 次中间重排 + 松手 1 次提交，拖动期间仅本地滑块重绘。

### 2.2 LINUX-011：滚动视口按 16ms 合帧，滚动条拖动去逐事件写库

- 级别/关联：P1，阅读页上下滚动模式（滚轮/触控板/拖动正文/滚动条）。
- 修复：
  - `AppState` 新增 `reader_scroll_render_timer: Option<slint::Timer>` 与 `reader_scroll_render_pending: bool`（仅会话内 UI 调度状态）。
  - 新增 `apps/reader-desktop/src/bindings/reader_scroll_render.rs`：`schedule_scroll_render` 用 `Rc::downgrade` 弱引用 + 16ms `SingleShot` 定时器，把一帧内多个滚轮/拖动事件合并为最多一次 `render_scroll_from_state`；`scroll_reader_to_y` 只同步更新 `reader_scroll_y`、字符偏移与 400ms 节流保存，然后调度合帧渲染；`flush_pending_scroll_render` 在拖动结束 `scroll_reader_end` 时立即补渲染最后一帧再落库/刷新 meta；`cancel_scroll_render` 在 `rebuild_reader_page`、`rebuild_scroll_reader_page` 时取消待触发帧，定时器回调校验路由仍为 `Route::Reader` 且 `reader_scroll_active`，避免旧帧覆盖新页或离页后误渲染。
  - `scroll_reader_to_ratio` 改为 `save_now=false`（沿用 400ms 节流），松手由 `scroll_reader_end` 统一保存，消除拖动滚动条每个 pointer move 的 SQLite 写。
  - 遵守 `XY-ARCH-011`：不改线程模型与 `async_tasks` 结果队列轮询契约，只在 UI 线程合并渲染调用，避免引入跨线程复杂度。

### 2.3 LINUX-012：逐字选区层按需实例化、字符模型按需投影、几何 move 代替 clone、菜单焦点一次性补焦

- 级别/关联：P2，阅读页与发现页菜单。
- 修复：
  - `apps/reader-desktop/ui/components/ReaderText.slint`：把选区矩形层包在 `if root.selection-active : Rectangle { ... for cell ... }` 条件容器中；无选区时不实例化整页/视口逐字 Slint 项。
  - `apps/reader-desktop/src/bindings/reader_spread.rs`：`apply_rendered_frame_side` 只投影 `slint::Image`，不再每帧调用 `to_slint_cells()`、不再新建/重设 `VecModel`；`clear_selection_projection` 清空两侧字符模型。
  - `apps/reader-desktop/src/bindings/reader.rs::start_selection` 与 `render_scroll_from_state`（选区存在时）调用 `reader_scroll_render.rs::project_cells`，仅在选区开始或滚动选区跟随重建时投影当前页/视口字符几何；拖动扩选只在同页几何内更新选区起止，不重建字符模型。
  - `render_scroll_from_state` 与 `rebuild_reader_page` 用 `std::mem::take(&mut page.geometry)` 把几何 move 到 Binder 会话状态，去掉每帧/每页整份 `ReaderPageGeometry` 深拷贝。
  - `DiscoverPage.slint` 新增 `source-menu-focus-pending`，由 `changed source-menu-open` 置位，30ms Timer 仅运行一次并清位；`DiscoverPanels.slint` 新增 `category-focus-pending`，`changed category-menu-open` 置位后一次性补焦点，不再常驻 30ms 聚焦。

## 3. 代码位置与行数门禁

- 新增文件：`apps/reader-desktop/src/bindings/reader_scroll_render.rs`（约 95 行，≤400 行门禁）；`bindings/mod.rs` 注册模块。
- 修改文件：`apps/reader-desktop/src/app_state.rs`、`main.rs`、`bindings/reader.rs`、`bindings/reader_rebuild.rs`、`bindings/reader_spread.rs`、`ui/components/ReaderText.slint`、`ui/components/ReaderLayoutSettings.slint`、`ui/components/DiscoverPanels.slint`、`ui/pages/DiscoverPage.slint`。
- 文档化约束：`app.slint` 保持 750 行（上限 760）；`bindings/reader.rs` 经 helper 外移后 2149 行，低于迁移旧文件基线 2170；未新增依赖、未改 `Cargo.lock`、未改 schema v11、未抬门禁基线。

## 4. 本地检查与已知并行门禁

- `cargo fmt --all -- --check`、`cargo fmt --manifest-path apps/reader-desktop/Cargo.toml -- --check`、`git diff --check` 通过。
- `python3 tools/ui_gate.py`：`app.slint=750 行；errors=0 warnings=0`。
- `CARGO_BUILD_JOBS=1 cargo check --offline --bin xingyue-reader-desktop`（仅类型检查，不做本地链接构建）通过，仅保留既有 `cover_memory.rs`/`search.rs` 死代码警告。
- `python3 tools/engine_gate.py` 本任务引入的 `bindings/reader.rs` 超基线已消除；当前仍报 4 项来自并行搜索/网络/浏览器工作区的既有文件（`crates/xy-reader-app/src/features/explore/feature.rs`、`crates/xy-reader-net/src/client.rs`、`crates/xy-reader-platform/src/browser/assist.rs`、`apps/reader-desktop/src/bindings/explore.rs`），不属于本轮改动，未修改、未抬基线。
- 编译构建按约定交由 GitHub Actions 执行；本地不链接 release 产物。

## 5. 构建与运行时复验

- （待 GitHub Actions 构建成功后补充构建编号、commit、产物 SHA-256 与前后对比实测数据。）

## 6. 未改动项与后续关注

- **hover 阴影与 femtovg 全量重绘**：Slint 1.19.1 femtovg 后端无局部脏区渲染，任何属性变化都会重绘整场景；书架卡片 hover 阴影使对应项阴影缓存失效。原型设计包含 hover 阴影，未在无视觉确认下删除；如后续 Windows 真机仍反馈悬停卡顿，再评估弱化阴影或减少 hover 属性变化。
- **`[profile.release] opt-level = "s"`**：`apps/reader-desktop/Cargo.toml` 当前为体积优化（`opt-level="s"`, `strip=true`, `codegen-units=16`, `lto=false`），与 `XY-PLAN-013 §6` 性能建议 `opt-level=3, lto="thin"` 不一致；会放大 CPU 光栅/合成耗时，但属构建发布策略，本轮不改，留作后续构建性能专项评估。
- **`install_task_polling` 16ms 常驻轮询**：实测空闲 0fps/0% CPU，且 `XY-ARCH-011` 明确结果队列由 UI 事件循环定时取走；本轮不改，避免破坏既有异步任务契约。
- 仍未覆盖：Windows 真机（含 DPI/真实 GPU 驱动）与平台专属项；Linux Xvfb+llvmpipe 对比只反映相对重绘/重排开销，不替代 Windows 真机验收。
