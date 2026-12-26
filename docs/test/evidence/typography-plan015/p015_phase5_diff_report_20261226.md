# XY-PLAN-015 Phase 5 差异与验收说明（2026-12-26）

- 范围：渲染桥接通，删除前端重复排版（`PageScene → xy-render → Slint Image`；选区/复制/查词使用后端页场景几何）。
- 基线：Phase 4 提交 `c428d0d`；本阶段改动未混入并行 UI WIP。

## 实现差异

| 模块 | 变更 | 说明 |
|---|---|---|
| `xy-text` | `PositionedGlyph.font_slot`（0 主字体 / 1 系统默认回退 / 2 异常字体诊断）；`parley_line.rs` 槽位输出并修复 unexpected 漏记 | `PageScene::Line` 的 glyph 携带字体槽位，序列化向后兼容 |
| `xy-render` | `PageRenderer` 支持主字体 + 唯一允许的回退字体（`new_with_fallback` / `font_count`）；新增 `render_scene_with_dpr` 与 `InvalidDpr`；`RenderContextKey { dpr_millis, font_hash, script_hash }` 与 `cache_key_with`；`PageCacheKey` 扩 `dpr_bits/font_hash/script_hash`；`scene_fingerprint` 纳入 `font_slot`；旧像素 golden 不变 | 主题、DPR、实际字体/回退链指纹、繁简/OpenCC 版本进页图缓存键 |
| `xy-reader-store` | `PageRenderSnapshot`（章节标题、`Arc<LayoutResult>`、主/回退字体字节、字体/繁简指纹）；`TextChapterLayout::last_render_snapshot()`；旧引擎与 Parley 分支均保存最后场景；Parley 新增 `layout_chapter_with_scene` 并去除复用 `script_fingerprint` | 组合根不触碰 store 内部排版细节 |
| `apps/reader-slice` | 删除 `src/reader_text.rs`（`ReaderTextLayout`）；新增 `reader_page.rs`（真实场景逐字命中矩形、跨行选区文本/矩形，跳过合成标题）与 `reader_render.rs`（按当前页渲染 RGBA、缓存与字体注册复用）；`composition/font_provider.rs` 将平台 `FontManager` 适配为 store `FontStackProvider`，`bootstrap.rs` 在系统默认字体可用时默认启用 Parley 生产链路（缺失时或设 `XY_LEGACY_LAYOUT=1` 回退旧兼容引擎保证离线启动仍可用）；`bindings/reader.rs` 图片/几何投影；`ReaderText.slint` 改为 `Image` + 选区 `Rectangle` + 手势层（`clip: true`） | 前端不再估算字宽或重排；主题/字号/字体/字距/行距/段距/缩进/繁简变化由 store 重排并刷新快照，页图缓存键随字体/繁简/DPR/主题变化失效 |
| `apps/reader-slice/Cargo.toml` | 新增 `xy-render` 依赖（仅渲染桥，不依赖 `xy-text` 场景类型，不引入旧引擎依赖） | `engine_gate.py` G7 通过 |

## 退出检查

- 前端无重复排版：`ReaderTextLayout` 零残留；`ReaderText.slint` 不再创建逐字 `Text`。
- 页图与选区来自同一 `PageScene`：`ReaderPageRenderer` 从 `TextChapterLayout::last_render_snapshot()` 渲染当前页；选区/查词/复制使用 `ReaderPageGeometry` 的真实 glyph 坐标（glyph 数量与字符数不一致时按行宽均分兜底）。
- 字体与缓存：主字体 + 系统默认回退槽位进入场景指纹与页图缓存键；DPR 影响画布像素尺寸但布局坐标保持逻辑像素；旧像素 golden 未变。
- 测试：`xy-text` 53、`xy-render` 12、`xy-reader-store --features compat-ports` 30、`reader-slice` 18（干净基线）、workspace（排除 `xy-local`）105 目标 474 passed、`xy-local` 15 passed。
- 门禁：`engine_gate.py --json` members=22 / 0 / 0；`ui_gate.py` `app.slint=687` 0 errors / 0 warnings；本阶段触碰 Rust 文件 `rustfmt --check` 通过。
- 新文件 229/176/39 行，均 ≤400；未改 schema v11。

## 尚未完成 / 边界

- 真机/桌面人工视觉验收（实际窗口内主题/字体/字号/字距/行距/段距/缩进切换、选区拖动、复制、查词、翻页、目录、退出恢复）未在本阶段无显示环境执行，留待验收与 Phase 8；本阶段以编译、单测、门禁与架构接线为完成证据。
- 并行 UI WIP 未触碰/未混入；`XY-SPEC-002 v0.3` 与总索引/README 同步仍归 Phase 8。
- Phase 6（字体选择 UI/按需下载/性能收口）、Phase 7（滚动模式）、Phase 8（文档/旧路径清理）仍待执行。