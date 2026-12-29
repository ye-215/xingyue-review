# XY-IMPL-066：CHAIN-05 阅读页内嵌图片与资源规则实施记录 v1.0

| 项目 | 内容 |
|---|---|
| 编号 | XY-IMPL-066 |
| 日期 | 2026-12-29 |
| 关联 | `XY-PLAN-024`、`XY-ADR-0018`、`XY-SPEC-002` §12、`XY-SPEC-003` §3、`XY-DESIGN-006` 附 |
| 状态 | 主体已实现并接入阅读页；限制与未验证项见文末（不得宣称全量完成） |

## 改动

- **模型/端口（Wave 1）**：`ChapterImageRef`、`FetchedChapterContent`、`DecodedImage`、`ImageAssetRequest`、`ImageAssetError`、`ImageAssetPort`；`ChapterContent` 增加 `resources`/`resource_diagnostics`（旧缓存/JSON 缺省为空）；`ChapterSourceAdapter::fetch_content` 默认回退旧 `fetch_text`；`HostChapterSourceRouter` 转发 `fetch_content`。
- **源提取与缓存（Wave 1）**：`xy-reader-source::pipeline::image_extract` 清理脚本/样式/注释并提取 `<img>`（`src/data-src/data-original/data-lazy-src`），HTML 实体解码、绝对/协议相对/根相对/目录相对 URL 解析与 `..` 规范化，拒绝 `javascript:`/`file:`/未显式允许的 `data:`，显式允许 `data:image/(png|jpeg|webp);base64,` 并标记 `decode_kind="base64"`；同 URL 去重（FNV64 `img-{16hex}`）、每章 ≤100、宽高比/百分比宽度计算；私有区 marker 经现有 `clean_content` 生成字符锚点并输出诊断。`source_map` 读取 `imageStyle/imageDecode/resourceRule` 进诊断（首期不执行 `resourceRule`），内容缓存使用 `"XYSRC1\n"` JSON 信封且兼容旧纯文本；多页拼接锚点加页偏移并跨页去重/封顶。章节内容缓存使用 `"XYCH1\n"` JSON 信封，`normalize_with_resources` 移除重复标题行时逐字重映射锚点。
- **排版（Wave 3）**：`parley_images::build_doc_with_images` 按 `anchor_char` 排序注入 `Block::Image`（行首前/行末后/章末追加；图片不占正文字符，`line_starts` 记录锚点）；`layout_chapter_with_images` 传入 `ChapterImageRef`，`LoadChapter` 将锚点经 `map_source_to_display` 映射到显示文本；过滤净化改变正文长度时仅 clamp 锚点（已知近似点）。
- **渲染（Wave 2/3）**：`xy-reader-render::image_decode` 用已锁定 `png 0.18` 解码 PNG（RGB/RGBA/灰度/灰度+Alpha，限额见 ADR-0018，中文错误）；`image_layer::ImageSceneLayer` 以 `@content_hash` 追加到 `PageItem::Image.id`，使页图/页帧/滚动瓦片缓存键含资源指纹，按 contain/最近邻/straight-alpha 合成到页图/滚动瓦片，未加载/失败保留纸墨占位。
- **桌面图片服务（Wave 2）**：`composition::image_assets::ImageAssetService` 实现 `ImageAssetPort`：共享全局 `ProxyHandle` + 挑战求解器 + 内存 CookieJar 的 `NetHttpFetcher`（timeout 10s、≤1.5MiB+1、Referer/请求头、`SourceCancel`、状态/截断/空体/content-type 校验），支持显式 base64/data URL；16 条/32MiB 内存 LRU 与 `CacheKind::Image`/Blob（`images/{sha256}.b64`）磁盘缓存；`composition::image_base64` 无依赖编解码。
- **阅读页接线（Wave 4）**：`bootstrap` 装配 `ImageAssetService` 并随 `OpenSliceResult` 注入 `AppState`；`reader_images::ensure_reader_images` 在章节刷新时按章节启动图片后台任务，切章 `SourceCancel.cancel()` 取消旧任务并清空已加载资源，`RequestGenerations` 等价代次（`reader_image_generation`）丢弃过期结果；回调更新 `reader_images` → `ReaderPageRenderer::set_image_assets`，分页重建当前页或用滚动视口重绘；失败去重收集并通过现有 `error_text` 显示中文提示，页面保持占位；补充 `reader_scroll_blit` 模块把 `blit_tile_into_viewport` 从 `reader_render.rs` 拆出以满足迁移文件行数棘轮。
- **测试**：源提取 2 项、章节资源缓存 2 项、PNG 解码/图片层 2 项、图片锚点注入 2 项、桌面 `image_assets` 纯函数 4 项（cache key/LRU/空/超限/非 PNG/base64 往返）；其中桌面测试模块仅源码落盘，受 3.9GiB 环境内存限制，`cargo test` 链接失败（SIGKILL），未实际运行。
- **文档**：新增本记录、`XY-ADR-0018`、ADR 索引 v1.8；更新 `XY-PLAN-024` 状态、`XY-SPEC-002/003` 与 `XY-DESIGN-006` 已实现口径与差异、总索引 v5.59、README、证据文件。

## 验证（真实执行）

- 根 `cargo fmt --all --check`、桌面 `cargo fmt --check`、`git diff --check`：通过。
- `python3 tools/engine_gate.py`：errors=0 warnings=0（members=15、target_crates=11/11、shells=2）。
- `python3 tools/ui_gate.py`：errors=0 warnings=0（`app.slint=759`，未改 Slint 文件）。
- `cargo check -p xy-reader-app --offline`、`(cd apps/reader-desktop && cargo check --offline)`：通过（仅既有 dead_code/unused 警告）。
- 库测试：`xy-reader-source`、`xy-reader-store`、`xy-reader-render`、`xy-reader-text` 离线全量测试通过（含新增 `image_extract` 2/2、`chapter_resource_cache` 2/2、`image_decode` 1/1、`image_layer` 1/1、`parley_images` 2/2）。
- 证据：`docs/test/evidence/remaining-chains-20261229/chain05_images.md`。

## 与计划/规格的差异（显式记录）

1. 依赖：`XY-PLAN-024` 约定不新增第三方 crate；实现给 `xy-reader-render` 增加已由 `vello_cpu` 锁定在 `Cargo.lock` 的 `png 0.18` 直接依赖边（无新包），已写 `XY-ADR-0018`，待用户复核是否接受。
2. 格式：计划限 JPEG/PNG/WebP；首期实际仅解码 PNG，JPEG/WebP 会得到 `UnsupportedFormat` 中文提示与纸墨占位。
3. 限额：计划写单图 ≤8MiB/4096×4096；实现为 ≤1.5MiB（data URL ≤2MiB）、边长 ≤8192、像素 ≤16,000,000。
4. 资源规则：`resourceRule`、`imageStyle` 首期仅记录诊断/读取基础宽高属性，未执行替换/前缀解码；`imageDecode` 仅支持显式 base64。
5. 锚点：正文过滤净化改变文本长度时，图片锚点仅做 clamp 近似映射（未逐字重映射）。

## 未完成/待复核

- 未在桌面 UI 实机/真机验证图片显示、滚动模式图片合成、切章取消、失败提示与内存/CPU 表现；桌面 `image_assets` 单测因环境内存不足未运行（需大内存主机补跑 `cd apps/reader-desktop && cargo test --offline image_assets`）。
- 未做真实外网/防盗链/Cloudflare 图片下载验收，未做图片缓存清理端到端验证。
- JPEG/WebP 解码、完整 `imageStyle/resourceRule` 执行、锚点精确重映射未实现。
- Windows 真机阅读页内嵌图片验收待做。
