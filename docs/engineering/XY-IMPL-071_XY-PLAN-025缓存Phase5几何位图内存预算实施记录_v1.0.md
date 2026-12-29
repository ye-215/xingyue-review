# XY-IMPL-071：XY-PLAN-025 Phase 5 几何、位图与内存预算实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-071 |
| 日期 | 2026-12-29 |
| 关联 | `XY-PLAN-025 v1.1` §7/§10 Phase 5、`XY-SPEC-002 §11.4`、`XY-SPEC-003 §2.9`、`XY-ARCH-011 §7` |
| 状态 | **Phase 5 部分落地（共享层组件与部分壳层接线）**；当前章几何、相邻章后台预排与切换命中复用已接入布局适配器与桌面渲染桥；Windows/Android 性能实测未完成，**Phase 5 未关闭** |

## 改动

- **渲染缓存默认上限（`xy-reader-render`）**：
  - `DEFAULT_PAGE_CACHE_BYTES` 由 40 MiB 调整为 **32 MiB**，`DEFAULT_STREAM_CACHE_BYTES` 由 48 MiB 调整为 **16 MiB**；同步既有默认容量断言与文档注释。
- **分页位图窗口（`xy-reader-render/src/bitmap_window.rs`）**：
  - 新增 `SharedPageFrame { width, height, rgba: Arc<[u8]> }`，以 Arc 共享像素缓冲，支持 `downsample_half()` 2×2 盒式降采样生成 0.5× 线性尺寸缩略页。
  - 新增 `PagedBitmapCache`：仅保留当前页原图 + 上一页/下一页各 1 张缩略图（窗口外立即淘汰）；旧原图翻页后降采样为缩略图再释放；按字节容量（默认 32 MiB）淘汰缩略图但不淘汰当前原图；单页超容量拒绝缓存；`set_window` 递增 generation，过期结果 `insert_full` 丢弃；`clear` 清空并失效 generation；不落盘。
  - 新增 4 项单测覆盖窗口滑动/缩略图生成/缩略图占位升级/generation 丢弃/预算淘汰/清空失效。
- **几何窗口缓存（`xy-reader-text/src/geometry_cache.rs`）**：
  - 新增 `GeometryCache`、`GeometryMode { Paginated, Scroll }`、`DEFAULT_GEOMETRY_CACHE_BYTES = 16 MiB`、`GEOMETRY_WINDOW_RADIUS = 1`、`estimate_snapshot_bytes()`。
  - 3 章窗口（当前章 ±1）：`focus_chapter`/`insert` 立即淘汰窗口外章节；`insert_neighbor` 支持预排相邻章而不改变当前章；`set_scope(scope, mode)` 在切书或切模式时清空；`get` 提升最近使用。
  - 布局互斥：分页模式写入时丢弃 `ContinuousLayout`（`continuous = None`），滚动模式写入时丢弃分页 `LayoutResult` 场景（保留空场景）；字体缓冲为 Arc 共享，估算不重复计字体字节。
  - 16 MiB 软上限：超限先淘汰非当前章，仅剩当前章时保留；不落盘。新增 3 项单测。
- **本地 TXT 区间索引缓存（`xy-reader-local/src/txt_index_cache.rs`）**：
  - 新增 `TxtIndexCache`（默认最多 **4 本**）：按路径+自定义目录规则+文件长度+修改时间作为键，复用 `Arc<TxtBook>`，命中提升 LRU，文件变化或规则变化自动重开；`clear` 清空；仅驻留内存、不落盘。新增 3 项单测。
  - **边界**：已作为共享层组件提供并从 crate 导出，尚未替换 `LocalTxtFileSource::fetch_text` 的整文件读取路径。
- **封面内存缓存（`apps/reader-desktop/src/bindings/cover_memory.rs`）**：
  - 新增 `CoverMemoryCache`（默认软上限 **8 MiB**）：按解码图尺寸估算 RGBA 字节，LRU 淘汰已加载/缺失条目，保留 Pending/Loading；`take_pending()` 供调度器批量提交；`clear()` 供图片缓存清理/失效复用；替换原 128 条上限 HashMap。
  - **边界**：首版缓存键沿用当前 URL/本地路径；后续补充批次已接入文件长度/mtime 元数据版本键（见下）；远程封面仍受既有 2 MiB 单图上限约束。
- **桌面阅读壳接线（`reader_render.rs` + `reader_memory.rs`）**：
  - `ReaderPageRenderer` 增加 `PagedBitmapCache`、当前模式与最近章节跟踪；分页渲染迁入新子模块 `reader_memory.rs`（避免超过 `engine_gate` 行数棘轮），`reader_render.rs` 保持 652 行（基线 697）。
  - 分页页图优先命中位图窗口当前页原图，未命中经 `PageCache` 光栅化后写入位图窗口；切章/切书/分页↔滚动切换立即清空页缓存、位图窗口与滚动瓦片缓存；`ensure_renderer` 字体变化仍清滚动瓦片缓存。
  - 滚动视口继续使用 16 MiB `StreamCache`（当前视口瓦片 + 预取下一瓦片）；进入滚动前清理分页缓存、进入分页前清理滚动缓存，二者不共存。
  - 清缓存任务成功后调用 `reader_page_renderer.clear_reader_memory()`，同步释放阅读页内存缓存。
  - **边界**：布局层仍只有单个 `TextChapterLayout`，几何缓存组件尚未接入多章预排/切章复用；缩略图仅生成与留存，尚未作为新页占位优先显示；`RenderedPage.rgba` 仍为 `Vec<u8>`，Slint 显示前仍有一份拷贝，Shell 双缓冲与滚动视口缓冲复用未实现。
- **文档**：新增本记录与 `docs/test/evidence/plan025/phase5_verification.md`；更新 `XY-PLAN-025` 状态与 Phase 5 注记、`XY-SPEC-003 §2.9`、`XY-SPEC-002 §11.4`、总索引 v5.67。

### 补充批次（继续推进，2026-12-29）

- **分页页图零复制共享与驻留副本**：将 `RenderedPage.rgba` 与 `SharedPageFrame.rgba` 统一为 `Arc<Vec<u8>>`，`SharedPageFrame::from_page_frame` 直接转移 `PageFrame` 缓冲（`Arc::new(vec)` 不复制像素）；桌面分页渲染不再经过 `PageCache` 二次缓存，统一由 `PagedBitmapCache`（默认 32 MiB）承载当前页原图与相邻缩略页，命中或冷渲染后直接把共享 Arc 交给显示桥；无图片页零像素复制，含图片页仅在共享原图之上复制一份用于叠加解码图片（缓存仍保留未叠图原图）。稳态为位图窗口 1 份 + Slint 显示帧 1 份，共 2 份。
- **滚动视口缓冲复用**：`ReaderPageRenderer` 持有 `scroll_buffer: Arc<Vec<u8>>`；每次滚动渲染取回上一帧缓冲并 `resize`/重铺背景，仅在旧帧仍被共享时由 `Arc::make_mut` 换新缓冲，避免每帧 `vec![0; out_bytes]` 分配；配合 Slint 显示帧构成双缓冲，稳态驻留 2 份。
- **本地 TXT 缓存接线**：`LocalTxtFileSource` 新增 `TxtIndexCache` 实例（`new` 默认创建，另提供 `with_txt_cache`/`txt_cache` 访问）；小文件与非 UTF-8 文本通过缓存复用已解码文本，不再每次 `fetch_text` 整文件读取+解码；UTF-8 大文件流式索引仍只缓存目录，正文读取维持原整文件解码切片路径，避免 BOM/区间偏移语义变化。
- **测试/检查**：`cargo check --tests --offline` 验证桌面测试代码（含 `RenderedPage.rgba` 类型变化后的渲染单测）可编译；桌面测试二进制仍未在当前 3.9 GiB 环境运行；共享层全 workspace 测试 519 项通过（新增未改变测试数量）。

### 第三批（TXT 流式区间读取，2026-12-29）

- 新增 `xy-reader-local/src/txt_range.rs`：`read_txt_book_range(&TxtBook, start, end)`。非流式从已解码文本按字节区间切片并校验边界（越界或落在多字节字符中间报错）；UTF-8 流式读取文件头 3 字节检测 BOM，若存在则把解码文本偏移整体 +3 后调用既有 `read_txt_range` 按原始文件区间读取，保留原始换行；非 UTF-8 流式报错。
- `LocalTxtFileSource::fetch_text` 对 `TxtIndexCache` 打开的 `TxtBook` 统一走 `read_txt_book_range`，不再回退整文件读取+解码；取不到缓存时才回退既有整文件路径；读取为空且 `start < end` 报“本地章节区间越界”。
- 新增 2 项单测（非流式 BOM/字符边界；大文件流式有/无 BOM 分段读取），`xy-reader-local` lib 7 passed、`txt_golden` 2 passed；全 workspace **521 项通过**。

### 第四批（封面缓存元数据键，2026-12-29）

- `CoverJobResult` 增加 `fingerprint: Option<(u64, u128)>`（文件长度 + 修改时间纳秒），后台任务校验封面文件/写盘后返回；`cover_version_key(base, fingerprint)` 生成 `基键#cover:<len>:<mtime_ns>` 版本化内存键。
- `finish_cover_probe` 解码成功后把 `CoverEntry::Loaded` 写入版本键，并在 `AppState.cover_versions` 登记基键→版本键映射，同时移除基键条目；`cover_image` 优先按版本键命中；版本键条目被 LRU 淘汰时退回基键重新探测，避免把版本键误当 URL/路径；失败/关闭显示封面/清图片缓存时同步清理映射。
- UI 线程仍不做 `is_file()`/元数据读盘，元数据全部来自后台探测结果；新增 1 项 `cover_version_key` 单测（键含路径/长度/mtime 且随元数据变化）。

### 第五批（分页缩略占位帧与异步升级，2026-12-29）

- `RenderedPage` 增加 `placeholder: bool`；`ReaderPageRenderer` 新增 `render_page_with_placeholder` 与 `upgrade_page`：当前页原图缺失但位图窗口存在相邻页降采样缩略图时，先返回 0.5× 缩略占位帧（几何仍取完整页场景），不立即光栅化；原图升级完成后 `insert_full` 写回位图窗口并移除同页缩略图。既有 `render_page` 保留测试/基准路径的同步原图语义（`#[cfg(test)]`）。
- 新增桌面模块 `reader_page_upgrade.rs`：占位帧展示后通过单次 `slint::Timer` 在下一事件循环轮次调用 `upgrade_page` 并回填页图与选区单元；定时器存放在 `AppState.reader_page_upgrade_timer`，重绘时先取消旧定时器，回调仅持有 `Weak` 并校验路由（`Route::Reader`）、非滚动模式、章节标题与页码，过期结果直接丢弃。
- `rebuild_reader_page` 改走 `render_page_with_placeholder` 并在占位时调度升级；`apply_rendered_frame` 提为 crate 内可见供升级回调复用。
- 新增 1 项 `reader_memory` 单测：翻到下一页再翻回上一页返回 0.5× 占位帧，`upgrade_page` 后恢复原图尺寸与缓冲长度，再次渲染不再返回占位。
- **边界**：首访新页（窗口内尚无该页缩略图）仍同步渲染原图；当前占位覆盖“翻回已访问相邻页/缩略图命中”路径，不改变首次冷渲染耗时；无 GUI 环境未实际观测占位帧上屏时序。

### 第六批（当前章几何接入布局适配器与桌面渲染桥，2026-12-29）

- 新增 `xy-reader-text/src/text_geometry.rs`（由 `text_layout.rs` 以 `#[path]` 引入，不改 `lib.rs` 行数）：`TextChapterLayout` 持有 `GeometryState { cache: GeometryCache, active: bool }`；新增 `sync_current_geometry(scope, mode, chapter_index, expected_title)`、`clear_geometry_cache()`、`clear_geometry_window()`、`reset_geometry()`、`geometry_summary()`。
- `last_render_snapshot()` 在几何激活时统一从 `GeometryCache` 当前章读取；`sync_current_geometry` 按当前模式裁剪快照（分页丢 `ContinuousLayout`、滚动丢分页场景），切书/切模式触发 `set_scope` 清空窗口，仅迁移标题匹配的本次排版快照（取消/过期任务快照不会覆盖当前章）。
- `update_viewport` 先保留当前帧并清空几何窗口；`clear_reader_memory()`（清缓存）同样清空几何窗口但保留当前页快照到 `last_render`；`prepare_book_scope` 切书时仅清空几何窗口不丢弃新书已排版快照。
- 桌面 `ReaderPageRenderer` 新增 `sync_geometry`；`rebuild_reader_page`、`rebuild_scroll_reader_page`、`render_scroll_from_state` 在读取布局/渲染前按书身份、`ReaderState.chapter_index` 与分页/滚动模式同步当前章几何，确保 `scroll_metrics` 等也从几何窗口读取。
- 新增 2 项 `text_layout` 单测：分页/滚动模式裁剪与切书重置；标题不匹配快照被拒绝、清几何缓存保留当前帧、`reset_geometry` 清空。
- **边界**：当前仅写入当前章条目（窗口 3 章容量/淘汰/软上限已由 `GeometryCache` 单测覆盖）；**相邻章后台预排与切换命中复用尚未接入阅读流程**，因此不宣称“多章预排”完成。

### 第七批（相邻章后台预排与切换命中复用，2026-12-29）

- **几何窗口复用结构**：`GeometryEntry` 增加 `layout: Option<ChapterLayout>` 与输入签名 `signature`，估算字节计入进度映射；`GeometryCache` 新增 `insert_neighbor_with_layout`、`has_layout`、`find_layout_by_signature`、`allows_prelayout`、`scope`。仍只保留 current±1，窗口外/预算淘汰/模式裁剪规则不变。
- **布局输入签名与命中**：`text_geometry.rs` 对 `LayoutOptions + LayoutSpec + 章节标题 + 显示文本 + 图片引用（含锚点/尺寸/头/解码提示）` 计算进程内签名；`TextChapterLayout::layout_chapter_with_images` 命中窗口内同签名布局时直接复用 `ChapterLayout` 并带回同次排版快照（经 `last_render` 迁移到新章索引，避免同内容跨索引命中后旧条目被窗口淘汰造成空页），不重复 Parley 排版。`prelayout_geometry_chapter` 在锁内校验激活/作用域/窗口/同签名去重，Parley 排版在锁外执行，写入前复核作用域，过期或窗口外结果丢弃。
- **模型/App 任务链**：`ChapterLayoutPort::prelayout_chapter_with_images` 增加默认空实现保持旧适配器兼容；`LoadChapter::prelayout_neighbor`（`load_chapter_prelayout.rs`）复用当前章的净化/繁简/图片锚点链路；**仅预排已有正文缓存的网络相邻章或本地 TXT**，不隐式触发网络请求。`ReaderFeature::begin_neighbor_prelayout` 生成 `ReaderPrelayoutTask` 与去重键（书作用域 + 当前章 + 排版规格 + 翻页模式），可读相邻章优先级 `下一章 > 上一章`，后台顺序执行、失败静默。
- **桌面调度与清理**：新增 `apps/reader-desktop/src/reader_page_prelayout.rs`，在 `refresh_after_action_with` 完成后且处于 `Route::Reader`/`Ready` 时提交后台任务；`AppState.prelayout_key` 去重，提交失败回滚键；清缓存成功与离开阅读页时清空该键，离开阅读页经 `ReaderPageRenderer::reset_geometry()` 彻底释放几何窗口与位图/滚动缓存。`bindings/reader.rs` 保持 2170 行棘轮上限。
- **测试**：新增 `crates/xy-reader-text/src/text_geometry_tests.rs`（独立测试模块，避免 `text_layout_tests.rs` 超过 400 行门禁）1 项：预排相邻章写入窗口并可按签名复用、切章后保留预排快照、窗口外预排被拒绝；`text_layout_tests.rs` 保持 367 行。
- **边界**：未缓存网络相邻章不会被预排（由自动缓存/按需加载负责，避免后台隐式联网）；本地 TXT 直接区间读取后预排。签名使用进程内 `DefaultHasher`，不落盘、不跨版本复用。首访未预排章节仍走正常同步排版；无 GUI/真机环境未实测切章命中后的主线程耗时与上屏时序，Windows/Android 真机未验收。

## 验证（真实执行）

- `cargo fmt --all -- --check`：通过。
- `cargo test -p xy-reader-text --offline --lib geometry_cache`：3 passed。
- `cargo test -p xy-reader-text --offline --lib geometry_tests`：1 passed（相邻章预排与命中复用）。
- `cargo test -p xy-reader-render --offline --lib`：9 passed（含新增 4 项位图窗口测试）。
- `cargo test -p xy-reader-local --offline txt_index_cache`：3 passed。
- `(cd apps/reader-desktop && CARGO_BUILD_JOBS=1 cargo check --offline)`：通过（仅既有未使用/dead_code 警告及新增缓存统计方法未在生产路径使用的 dead_code 警告）。
- `(cd apps/reader-desktop && CARGO_BUILD_JOBS=1 cargo check --tests --offline)`：通过（验证测试代码可编译；未链接/运行测试二进制）。
- `cargo check -p xy-doctor --offline`：通过。
- `cargo test --workspace --offline`：全部通过；`-- --list` 共 **524 项**可执行测试（Phase 4 为 509 项，Phase 5 已新增共享层 15 项）。
- `python3 tools/engine_gate.py`：errors=0 warnings=0。
- `python3 tools/ui_gate.py`：errors=0 warnings=0（`app.slint=759`，未改 Slint）。
- 桌面 `cover_memory` 2 项单测在 3.9 GiB 云主机编译测试二进制时 OOM 被系统终止，未运行；详见 `phase5_verification.md`。

## 未完成/边界

- Phase 5 未关闭：当前章几何、相邻章后台预排（仅已缓存网络章/本地 TXT，current±1）与切换签名命中复用已接入布局适配器/桌面渲染桥；Windows/Android 真机内存、RSS、帧时、p95 未实测（Linux headless `bench`/`scroll_bench` 实测见 `phase5_verification.md`，不替代双端验收）。已落地的位图 Arc 共享、桌面稳态 ≤2 份驻留、滚动视口缓冲复用、TXT 流式按区间读取与预排命中需真机复核；几何/位图无落盘（已满足）。
- 未做 Windows/Android 内存/RSS/帧时/p95 实测，不能宣称性能验收达标；Linux headless `bench`/`scroll_bench` 已按 16 MiB `StreamCache` 重跑（见验证记录），仅作主机代理参考。
- Phase 6 UI 子页/浮层与 Phase 7 双端验收未开始。
