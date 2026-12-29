# XY-IMPL-071：XY-PLAN-025 Phase 5 几何、位图与内存预算实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-071 |
| 日期 | 2026-12-29 |
| 关联 | `XY-PLAN-025 v1.1` §7/§10 Phase 5、`XY-SPEC-002 §11.4`、`XY-SPEC-003 §2.9`、`XY-ARCH-011 §7` |
| 状态 | **Phase 5 部分落地（共享层组件与部分壳层接线）**；多章几何预排接线、缩略图占位展示、Shell 双缓冲、TXT 缓存/封面元数据键接线及 Windows/Android 性能实测未完成，**Phase 5 未关闭** |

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
  - **边界**：缓存键沿用当前 URL/本地路径，尚未接入尺寸与文件 mtime 元数据；远程封面仍受既有 2 MiB 单图上限约束。
- **桌面阅读壳接线（`reader_render.rs` + `reader_memory.rs`）**：
  - `ReaderPageRenderer` 增加 `PagedBitmapCache`、当前模式与最近章节跟踪；分页渲染迁入新子模块 `reader_memory.rs`（避免超过 `engine_gate` 行数棘轮），`reader_render.rs` 保持 652 行（基线 697）。
  - 分页页图优先命中位图窗口当前页原图，未命中经 `PageCache` 光栅化后写入位图窗口；切章/切书/分页↔滚动切换立即清空页缓存、位图窗口与滚动瓦片缓存；`ensure_renderer` 字体变化仍清滚动瓦片缓存。
  - 滚动视口继续使用 16 MiB `StreamCache`（当前视口瓦片 + 预取下一瓦片）；进入滚动前清理分页缓存、进入分页前清理滚动缓存，二者不共存。
  - 清缓存任务成功后调用 `reader_page_renderer.clear_reader_memory()`，同步释放阅读页内存缓存。
  - **边界**：布局层仍只有单个 `TextChapterLayout`，几何缓存组件尚未接入多章预排/切章复用；缩略图仅生成与留存，尚未作为新页占位优先显示；`RenderedPage.rgba` 仍为 `Vec<u8>`，Slint 显示前仍有一份拷贝，Shell 双缓冲与滚动视口缓冲复用未实现。
- **文档**：新增本记录与 `docs/test/evidence/plan025/phase5_verification.md`；更新 `XY-PLAN-025` 状态与 Phase 5 注记、`XY-SPEC-003 §2.9`、`XY-SPEC-002 §11.4`、总索引 v5.67。

## 验证（真实执行）

- `cargo fmt --all -- --check`：通过。
- `cargo test -p xy-reader-text --offline --lib geometry_cache`：3 passed。
- `cargo test -p xy-reader-render --offline --lib`：9 passed（含新增 4 项位图窗口测试）。
- `cargo test -p xy-reader-local --offline txt_index_cache`：3 passed。
- `(cd apps/reader-desktop && CARGO_BUILD_JOBS=1 cargo check --offline)`：通过（仅既有未使用/dead_code 警告及新增缓存统计方法未在生产路径使用的 dead_code 警告）。
- `cargo check -p xy-doctor --offline`：通过。
- `cargo test --workspace --offline`：全部通过；`-- --list` 共 519 项可执行测试（Phase 4 为 509 项，新增共享层 10 项）。
- `python3 tools/engine_gate.py`：errors=0 warnings=0。
- `python3 tools/ui_gate.py`：errors=0 warnings=0（`app.slint=759`，未改 Slint）。
- 桌面 `cover_memory` 2 项单测在 3.9 GiB 云主机编译测试二进制时 OOM 被系统终止，未运行；详见 `phase5_verification.md`。

## 未完成/边界

- Phase 5 未关闭：几何缓存尚未接入多章布局与优先级预排；缩略图占位优先展示未接线；页图驻留副本 ≤2、Shell 双缓冲、滚动视口缓冲复用未完成；TXT 区间索引缓存未接入本地章节读取；封面缓存键未含尺寸/mtime；几何/位图无落盘（已满足）。
- 未做 Windows/Android 内存/RSS/帧时/p95 实测，不能宣称性能验收达标；既有 `scroll_bench` 数据对应 48 MiB `StreamCache`，本轮未重跑。
- Phase 6 UI 子页/浮层与 Phase 7 双端验收未开始。
