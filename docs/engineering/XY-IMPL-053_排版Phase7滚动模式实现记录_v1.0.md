# XY-IMPL-053：排版 Phase 7 滚动模式实现记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-IMPL-053 v1.0 |
| 日期 | 2026-12-27 |
| 对应计划 | `XY-PLAN-015` Phase 7（滚动模式） |
| 设计依据 | `XY-DESIGN-006 v1.0（补充 7）`、`XY-ARCH-007/008`、`XY-DESIGN-005`、整合原型 `docs/design/ui-prototype-paper-ink-integrated-v1.html` |
| 状态 | 代码、单测、门禁、Android check 与性能基准完成；无显示环境人工视觉/手感验收留 Phase 8 |

## 1. 目标与范围

- 按 `XY-PLAN-015` Phase 7 实现整章连续滚动阅读：与覆盖/滑动共用 `xy-text` 整形、断行、中文薄规则、章首标题块、段距/缩进/对齐、字体回退与繁简转换，不另写排版引擎。
- 视口按 512 逻辑像素瓦片渲染并 LRU 回收，不生成整章单张页图；缓存键覆盖布局、场景、栏宽、块范围、瓦片、主题、DPR、字体/回退链、繁简指纹。
- 接通 Slint 滚动输入、滚动条、底栏进度、跨视口选区/查词、模式切换/恢复、窗口/设置变化重排；更新 `XY-DESIGN-006` 与整合原型，去掉「上下滚动后续独立阶段」旧口径。
- 不含：横向滑动/封面翻页动画、自动翻页真实定时器、全书跨章搜索、竖排/多栏。

## 2. 代码落点

| 层 | 文件 | 内容 |
|---|---|---|
| 排版核心 | `crates/xy-text/src/parley_continuous.rs`（新增） | `ContinuousLayout` / `ContinuousLineRef` / `layout_continuous`；复用 `shape_rich`、`plan_chapter_title`、`heading_font_size`；输出行盒/图片/分隔线/总高度/字体与回退/缺字/整章指纹；`viewport_scene` / `tile_scene` / `visible_lines` / `scroll_y_for_char_offset` / `char_offset_for_scroll_y`；切片与偏移回读统一 0.01px 视口边界容差，偏移 0 固定回章首顶部显示合成标题 |
| 排版核心 | `crates/xy-text/src/{lib.rs,parley_layout.rs}` | 导出 `ContinuousLayout`/`ContinuousLineRef`；`ParleyLayoutEngine::try_layout_continuous` / `try_layout_continuous_with_title` |
| 渲染与缓存 | `crates/xy-render/src/stream.rs`（新增） | `StreamCache` LRU（默认 48 MiB）、`StreamCacheKey`、`stream_cache_key`；布局/场景/栏宽/块范围/瓦片/主题/DPR/字体/繁简隔离；单测覆盖键隔离、命中跳过渲染、错误不污染缓存、LRU 淘汰、超大帧不挤入、remove/clear |
| 渲染与缓存 | `crates/xy-render/src/{lib.rs}` | 重导出 `PageFrame` 与 stream 模块 API |
| store 适配 | `crates/xy-reader-store/src/compat/{parley_adapter.rs,text_layout.rs}` | 同一 `ParleyLayoutEngine` 同时产出分页与连续布局；`PageRenderSnapshot` 增 `continuous` / `line_starts` / `chapter_text` 与滚动高度、最大滚动、偏移 ↔ 滚动、视口切片、整章字符截取方法 |
| slice 渲染桥 | `apps/reader-slice/src/reader_page.rs` | `ReaderPageGeometry::from_scene_with_block_bases` 将视口行映射为章节级字符索引，选区/查词跨视口仍按原文偏移 |
| slice 渲染桥 | `apps/reader-slice/src/reader_render.rs` | `SCROLL_TILE_HEIGHT=512`；`scroll_metrics` / `scroll_y_for_offset` / `offset_for_scroll_y` / `chapter_text_range` / `scroll_layout_fingerprint` / `render_scroll_viewport`（相交瓦片缓存渲染、下一瓦片预取、按绝对像素边界合成视口，避免小数 DPR 接缝；字体变化清空流缓存） |
| slice 状态/交互 | `apps/reader-slice/src/{app_state.rs,main.rs,shell/window.rs}` | 滚动位置/最大值/总高/视口高/激活/章节标题与索引/布局指纹/同步偏移/保存节流字段；窗口尺寸重排改走锚点刷新 |
| slice 状态/交互 | `apps/reader-slice/src/bindings/{reader.rs,settings.rs}` | 滚动重建与重锚、滚轮/拖动 `scroll-by`、滚动条 `scroll-to`、行滚动 `line`、拖动结束保存、翻页/翻空格 85% 视口滚动、章末/章首切相邻章、底栏字符进度与滚动状态、整章选区文本与查词、布局/章节/偏移变化或指纹变化强制重锚、保存失败提示且继续重试；`commit_settings` 滚动模式按原文锚点重建，失败回退分页并提示 |
| Slint UI | `apps/reader-slice/ui/components/ReaderText.slint` | `scroll-mode`、拖动滚动 `scroll-by`、`scroll-drag-end`、滚轮 `scroll-event`（方向已核对 Slint Flickable/winit 约定）；滚动模式单击只切换 chrome |
| Slint UI | `apps/reader-slice/ui/pages/ReaderPage.slint` | 滚动属性/回调；右侧滚动条（轨道点击/拖动，主题 token）；底栏页码替换为「本章 x% · 字符 a / b」与滚动进度条；非滚动模式保持原分区点击翻页 |
| Slint UI | `apps/reader-slice/ui/{page_ui.slint,app.slint}`、`src/ui_model.rs` | `ReaderUi` 新增 4 个滚动属性与 4 个回调、窗口包装转发、页面 → 全局回调绑定；滚动模式下 ↑/↓ 方向键行滚动 |
| Slint UI | `apps/reader-slice/ui/components/ReaderSettingsSheet.slint` | 「上下滚动」卡启用（副标题「整章连续滚动，长章节按视口分块渲染」），点击写入模式 2；底部说明更新为按原文偏移恢复位置 |
| 原型 | `docs/design/ui-prototype-paper-ink-integrated-v1.html` | 启用滚动卡；滚动模式在阅读体内部连续展示全章、滚轮/按钮按 85% 视口滚动、底栏「本章 x% / 字符 a / b」、设置重绘保持滚动比例 |

## 3. 行为口径

- **章末/章首**：章末继续向下滚、`PageDown`、`Space`、底栏下一屏 → 有下一章切下一章（偏移 0）；章首继续向上滚、`PageUp`、底栏上一屏 → 有上一章切上一章；无邻章停在边界。
- **进度**：滚轮/拖动按 400ms 节流保存，滚动条释放、翻屏/切章前、退出阅读前立即保存；进度与书签始终按章节字符偏移，不存页码。
- **选区/查词**：视口几何 `cell.index` 为章级字符偏移；选区文本从整章正文截取；高亮矩形只覆盖当前可见行盒，完全滚出视口清空；复制/查词仍传原字符范围。
- **回退**：连续布局缺失或错误时 `rebuild_scroll_reader_page` 回退分页并设错误文案「当前章节不支持滚动排版，已回退分页显示」；`reader_scroll_active=false` 时翻页按钮/快捷键仍走分页。
- **滚动坐标口径**：`scroll_y` 以整章布局顶边为 0（范围 `[0, max_scroll]`，`max_scroll = height - viewport_height`）；视口切片取 `[scroll_y, scroll_y + viewport_height]`，锚点定位直接把目标行顶对齐视口顶边（不再减正文上边距），偏移回读以 `scroll_y` 为视口顶边基准；偏移 0 固定显示章首顶部与合成标题。
- **布局变化**：章节标题/章节索引/同步偏移/整章布局指纹任一变化即触发原文锚点重定位；字体、字号、字距、行距、段距、缩进、繁简、窗口宽度都会改变布局指纹；主题与 DPR 通过流缓存键隔离并重渲染。

## 4. 验证与证据

- 单测：`crates/xy-text/tests/parley_phase7_continuous.rs`（4：分页断行一致/章首标题只出现一次、锚点闭环与边界、瓦片无缺口覆盖与图片/分隔线、空章不可滚）；`crates/xy-render/src/stream.rs` 内嵌 3 个缓存单测；`apps/reader-slice/src/reader_render.rs` 新增滚动视口渲染/锚点/选区/主题/缓存隔离测试。
- 性能基准：`cargo run --release -p xy-render --example scroll_bench -- --runs 11`，证据 `docs/test/evidence/typography-plan015/p015_phase7_perf_20261227.txt`：
  - 5,000 字章连续布局 p50 **2.096ms** / p90 2.282ms；10,000 字章 p50 **4.143ms** / p90 4.161ms（仅布局切换/重排时执行，滚动不重排）。
  - 视口切片 p50 0.006ms、锚点回读 p50 0.0038ms（10k 字章）。
  - 512px 瓦片冷渲染 p50 **6.397ms** / p90 6.614ms（900×640 @DPR1.25，2.3MB/瓦片）；缓存命中 0.00046ms。
  - 10k 字章 16px/步模拟滚动 4,521 步：p50 0.018ms / p90 0.019ms / max 6.733ms，>16.7ms 帧 **0**；缓存 21 瓦片 / 46.1MiB（上限 48MiB）；进程 RSS/HWM **102.3MiB**。
- 门禁：`ui_gate.py` `app.slint=741` errors=0 warnings=0；`engine_gate.py` members=22 errors=0 warnings=0；39 个触碰 Rust 文件 `rustfmt --check` 通过；slice 全量 **24 passed / 2 ignored**（坐标基准修复后），根 workspace `--workspace --exclude xy-local` **106 目标 484 passed**，`xy-local` 通过，10 个核心 crate Android aarch64 check rc=0；完整记录见 `docs/test/evidence/typography-plan015/p015_phase7_checks_20261227.txt` / `p015_phase7_diff_report_20261227.md`。

## 5. 边界与后续（Phase 8）

- 无显示环境未执行人工视觉/手感验收（真实滚轮/触控板/拖动滚动条、四主题、三尺寸窗口、Android 真机帧率），仅完成算法/渲染/缓存/几何自动化与 release 基准模拟。
- 流缓存与布局仅在 UI 线程同步调用；超长章节（数十万字）整章布局耗时随字数线性增长，建议 Phase 8 评估按块/段落分段布局，本阶段按规格“整章连续布局”实现。
- 回退分页时 Slint 仍处于 `turn-mode-index=2`，正文点击/拖动不走分页（按钮/快捷键可用）；仅旧布局回退等异常路径出现，Phase 8 可视需要补显式状态属性。
- 自动翻页仍为本地预览；全书跨章搜索、对齐方式、页边距仍非本阶段范围。
