# XY-IMPL-079：LINUX-005d Phase 2 订阅正文图片渲染与缓存复验记录 v1.0

- 日期：2026-12-30
- 范围：`LINUX-005d Phase 2` 订阅正文内嵌图片的 URL 提取、`ImageAssetPort` 下载/PNG 解码/缓存、订阅舞台文本/图片块渲染、失败与不支持格式中文占位、切文/关闭舞台取消与过期结果丢弃
- 依据：`XY-PLAN-027 §3.5.4`、`XY-IMPL-078`、`docs/test/evidence/linux-gui-20261230/01_issue_register.md`、`XY-TEST-005`
- 代码提交：
  - `fce5c6c feat(subscription): 实现订阅正文图片下载解码缓存与舞台块渲染`
  - `96c6e67 style(desktop): 补齐独立桌面壳 rustfmt 格式`（仅格式修正：`apps/reader-desktop` 内 `cargo fmt`，不改功能）
- 构建产物：
  - `build-linux-011`：run `52668752597`，commit `fce5c6c`，`built_at_utc: 2026-12-30T03:18:18Z`；tar 包 SHA-256 `470e87ef3aba5f70d828a4131b61ffffb8b0281b5e11611590c63f856ef2d3f8`，可执行文件 SHA-256 `02b0a62b0e8b28f3482d811e93d2fbcf3a021478897a53bf857ca7eef12697be`（BuildID `fc6cb3da20cb3d6fa4e56b1932ee589face86af5`）
- 状态：已实施并通过 Linux GUI 复验；`LINUX-005d` Phase 2 完成，`XY-PLAN-027` 范围内问题全部关闭

## 1. 修复结果总览

| 验收项 | 实现位置 | 复验结论 |
|---|---|---|
| 正文块级内容模型与图片引用元数据 | `crates/xy-reader-model/src/subscription/article_content.rs`、`ports/article_content_port.rs` | 通过：`ArticleContent { text, images }`、`ArticleImageRef { id, url, alt, char_offset, placeholder_chars, decode_kind }`；`ArticleContentPort::load_article_content_with_images` 保留旧接口默认兼容，`ArticleReadingView.content_images` 透传 |
| HTML `<img>` 提取、URL 规范化与去重 | `crates/xy-reader-net/src/feed/article_images.rs`、`article.rs`、`html.rs` | 通过：覆盖 `src`/`data-src`/`data-original`/`data-lazy-src`、相对/根相对/协议相对 URL 解析、危险 scheme 过滤、`data:image/*;base64` 限额、同 URL 去重与 Unicode 字符锚点；新增 2 项集成测试通过 |
| 订阅舞台图片后台加载与 PNG 缓存 | `apps/reader-desktop/src/bindings/subscription/subscription_images.rs` | 通过：复用 `AppState.image_assets`（`ImageAssetPort`），PNG 成功解码并显示；缓存文件生成、`content_cache_entries.kind='image'` 登记；重启后磁盘缓存命中且不回源 |
| 文本/图片块顺序渲染 | `SubscriptionStagePage.slint`、`SubscriptionReader` 绑定 | 通过：正文段落、PNG 图片按原位置显示；图片 480×270 按比例渲染，滚动可看后续段落与占位 |
| 不支持格式与加载失败占位 | `ImageAssetError::user_message()`、`build_stage_blocks` | 通过：JPEG 显示「图片格式不受支持（当前仅支持 PNG）」，404 显示「图片下载失败：HTTP 404」，均带 `[图片：alt]` 中文占位且不崩溃 |
| 切换文章/关闭舞台取消与过期结果丢弃 | `SubscriptionImageState` 代次/取消/文章 ID 校验、`reset_subscription_images` | 通过：切到第二篇只显示第二篇图片；慢图请求在关闭舞台后返回，详情页无旧图回填、进程存活；重开第一篇显示正确图片 |
| 约束：不新增依赖、不改 schema、UI 线程不触网/不读盘 | 代码审查与构建 | 通过：复用既有 `ImageAssetService`/`png 0.18.1`、`CacheKind::Image`；未新增依赖、未改 `Cargo.lock` 与数据库 schema；异步任务由 `TaskSpawner` 执行 |

## 2. 代码改动明细

### 2.1 模型与端口

- 新增 `crates/xy-reader-model/src/subscription/article_content.rs`：
  - `ArticleContent { text: String, images: Vec<ArticleImageRef> }`。
  - `ArticleImageRef { id, url, alt, char_offset, placeholder_chars, decode_kind }`；`id` 按规范化 URL 去重生成，`char_offset`/`placeholder_chars` 以最终文本的 Unicode 标量位置定位。
- `ArticleContentPort`：保留 `load_article_content`，新增带默认实现的 `load_article_content_with_images`（默认返回旧文本 + 空图片列表，兼容现有实现/假件）。
- `ArticleReadingView` 增加 `content_images: Vec<ArticleImageRef>`；`xy-reader-app` 导出新类型并透传输出；`CompositeArticleContent` 覆写带图读取，保证真实源/夹具路由一致。

### 2.2 正文 HTML 图片提取（`xy-reader-net`）

- 新增 `crates/xy-reader-net/src/feed/article_images.rs`（约 249 行）：
  - 提取 `<img>`，地址优先级 `data-src` → `data-original` → `data-lazy-src` → `src`；使用 `url` crate 解析相对、根相对、协议相对与绝对 URL。
  - 拒绝 `javascript:`、`file:` 与非白名单 `data:`；支持 `data:image/(png|jpeg|jpg|webp);base64,`，编码长度上限 2 MiB；普通 URL 上限 2048 字符，单文最多 100 个图片引用。
  - 同 URL 复用同一 `id`（同一文章内重复图片只下载一次，仍保留各自占位）；alt/title 做实体解码、空白压缩与 `<`/`>` 清理；保留 Phase 1 `[图片]`/`[图片：alt]` 占位并记录其字符位置。
- `article.rs`：新增 `extract_article_content(html, base_url)`；`load_article_content_with_images` 在文章页返回正文与图片元数据；feed 自带全文与媒体类保持 `text_only`。
- `html.rs`：抽出 `sanitize_image_alt`/`image_placeholder_text` 并公开 `find_tag_end`/`extract_attr` 给提取模块，避免占位规则重复。

### 2.3 桌面端异步图片状态与舞台块投影

- 新增 `apps/reader-desktop/src/bindings/subscription/subscription_images.rs`（约 363 行）：
  - `SubscriptionImageState` 持有 `generation`、`SourceCancel`、当前 `article_id`、已加载图片（`slint::Image` + aspect）与错误文案表。
  - `ensure_subscription_images` 仅在 `ArticleReady` 时读取 `content_images`；按 `id` 去重后通过 `TaskSpawner` 后台调用 `ImageAssetPort::load_image`（复用 `AppState.image_assets` 的 HTTP 超时/content-type/PNG 解码/内存 LRU/磁盘缓存能力）。线程内不触网、不读盘。
  - `apply_image_result`/`record_error` 在写入前校验 `generation` 与 `article_id`；过期结果直接丢弃。`reset_subscription_images` 在打开新文章、关闭舞台、关闭阅读器时取消旧任务、递增代次并清空已加载/错误状态与 Slint block 列表。
  - `build_stage_blocks` 将当前页文本按图片占位切成文本/图片块：加载中、失败与不支持格式显示 `[图片：alt]\n提示` 占位；跨页占位片段从当前页裁掉，图片只在起始页显示。
- `AppState` 增加 `sub_images` 字段并在 `main.rs` 初始化；`subscription_reader.rs` 从 `view.layout.page_span` 生成 blocks 并调用 `ensure_subscription_images`，在 `MediaReady`/`Loading`/`Error` 清空 blocks，`begin_open_subscription_article` 调 `reset_subscription_images`。

### 2.4 Slint 界面

- `apps/reader-desktop/ui/pages/SubscriptionStagePage.slint`：
  - 新增 `ArticleStageBlock { kind, text, has-image, image, aspect }` 与 `blocks` 属性。
  - 文章区按 blocks 渲染文本块与图片块；图片高度按 aspect 限制 120–360px、`image-fit: contain`；占位样式使用现有 Theme token，保留无 blocks 时 `root.text` 回退。
- `ui/page_ui.slint` 增加 `sub-reader-blocks` 并导入类型；`routes/SubscriptionRoutes.slint` 透传 `blocks`。

### 2.5 测试补充

- `crates/xy-reader-net/tests/feed_article.rs` 新增：
  - `extraction_collects_resolved_image_refs_with_char_offsets`：验证根相对/相对 URL 解析、实体解码、同 URL 去重 id、`javascript:` 过滤及占位字符锚点。
  - `fetches_article_page_with_image_metadata`：验证文章页抓取返回图片元数据与正文占位。
- `subscription_images.rs` 内置 2 个桌面单测：`page_blocks_split_text_and_keep_image_order`、`cross_page_placeholder_is_removed_without_showing_image`。

## 3. 自动化验证

本地执行命令与结果：

| 检查项 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过 |
| `cd apps/reader-desktop && cargo fmt -- --check` | 通过（`96c6e67` 补齐独立桌面壳格式） |
| `python3 tools/ui_gate.py` | 通过：`app.slint=759 行; errors=0 warnings=0` |
| `python3 tools/engine_gate.py` | 通过：v1.6，members=15，target_crates=11/11，errors=0 warnings=0 |
| `cargo test --offline -p xy-reader-app --lib` | 41 passed |
| `cargo test --offline -p xy-reader-net --test feed_article` | 7 passed（含新增 2 项） |
| `cd apps/reader-desktop && cargo check --tests --offline` | 通过（Slint 编译通过，仅既有 warnings） |

未运行项：桌面二进制完整 `cargo test` 与本地 debug 链接受 4 GiB 内存限制未执行；`subscription_images.rs` 的 2 个桌面单测已通过 `cargo check --tests` 编译检查，实际运行由 GitHub release 构建与 Linux GUI 实测覆盖，不宣称桌面单测全量运行。

## 4. GitHub Linux 构建与 GUI 复验

### 4.1 产物与复验环境

- `build-linux-011`（run `52668752597`）产出 `xingyue-reader-desktop-linux-x86_64.tar.gz`；下载后核对：`VERSION.txt` commit `fce5c6cd3e1245987eae94b3820ccc8267d9cd96`；`SHA256.txt` 与解压后 `xingyue-reader-desktop` SHA-256 一致（`02b0a62b...`）。
- 复验环境：Xvfb `:101` + openbox，`LIBGL_ALWAYS_SOFTWARE=1`，数据目录 `XINGYUE_DATA_DIR=/tmp/xy8test/data`；本地 Threading HTTP 夹具 `127.0.0.1:8765`，请求日志 `/tmp/xy8test/http.log`。
- 夹具文章：
  - `articles/1.html`：正文依次含 PNG `/img/test.png`（alt「测试图片」）、JPEG `/img/photo.jpg`（alt「JPEG 图片」）、404 `/img/missing.png`（alt「缺失图片」），每张图前后有可区分的段落。
  - `articles/2.html`：`/img/test2.png`（alt「第二张图」，独立紫红色图用于切文辨别）。
  - 临时慢图验证：临时将 `articles/2.html` 图片改为 `/img/slow.png`（服务器延迟 1.5s），验证后已恢复原夹具。
- 测试数据在应用首次初始化后以 SQLite 直接写入：`subscription_sources(id='sub-test', source_url='http://127.0.0.1:8765/feed.xml', name='星阅测试订阅源', kind='article')`，`subscription_articles` 写入 `art-1`（`/articles/1.html`）与 `art-2`（`/articles/2.html`），`content=NULL` 每次进入从文章页抓取。
- 截图证据归档：`docs/test/evidence/linux-gui-20261230/xy-impl-079/`。

### 4.2 复验步骤与结果

1. **订阅列表**：启动后进入订阅页，显示来源「星阅测试订阅源」与两篇文章「配图文章：PNG与不支持格式」「第二篇：切换清理测试」（`001_subscription_list.png`）。
2. **第一篇 PNG 渲染与位置**：进入资源详情点「阅读文章」，HTTP 日志出现 `GET /articles/1.html 200`、`GET /img/test.png 200`、`GET /img/photo.jpg 200`、`GET /img/missing.png 404`；舞台正文先显示标题/首段，紧接显示 480×270 测试 PNG（红/绿底色、黄圆、`XY TEST PNG` 字样），与正文段落顺序一致（`002_article1_png_rendered.png`）。
3. **缓存落盘与 DB 登记**：
   - `cache/images/` 生成 `a8018ecbd423cd401f4413ad3bb247c47d85ebb9adec59f7455fd99854b0c711.b64`（3208 bytes）；
   - SQLite `content_cache_entries` 存在 `cache_key='image:a8018ec...'`、`kind='image'`、`relative_path='images/a8018ec...b64'`、`content_hash='701f32df...e2d20bb7'`、`byte_size=2405`；
   - 切到第二篇后新增第二个缓存文件 `2cf591c13b994a0d580a768185de259d3e6d45e8624d1227ac83edafb0ec6b81.b64`（3016 bytes），未覆盖第一篇缓存。
4. **滚动与中文占位**：在文章区滚轮下滚，依次可见「PNG 图片之后的段落…」、JPEG 占位「[图片：JPEG 图片] / 图片格式不受支持（当前仅支持 PNG）」、JPEG 后续段落、404 占位「[图片：缺失图片] / 图片下载失败：HTTP 404」及缺失后续段落；底部页码状态「第 1/1 页 · 字符偏移 0」（`003_article1_placeholders.png`）。两种失败均不崩溃。
5. **切换文章与图片隔离**：返回列表点第二篇进入舞台，HTTP 日志出现 `GET /articles/2.html 200`、`GET /img/test2.png 200`；舞台只显示第二篇的紫红边框「ARTICLE 2 PNG」，无第一篇图片残留（`004_article2_switch_render.png`）。
6. **关闭舞台取消与过期结果丢弃**：临时让第二篇指向延迟 1.5s 的 `/img/slow.png`，打开文章后约 0.25s 点返回关闭舞台；约 2s 后服务器返回 `GET /img/slow.png 200`，此时页面停留在资源详情，无图片回填、进程存活无 panic（`005_close_stage_during_slow_load.png`）。恢复夹具后重新打开第一篇：HTTP 日志出现 `GET /articles/1.html 200`、`GET /img/photo.jpg 200`、`GET /img/missing.png 404`，**没有** `GET /img/test.png`（命中缓存），舞台仍显示第一篇测试 PNG，无慢图/第二篇图片回填（`006_reopen_article1_no_stale.png`）。
7. **进程重启后的磁盘缓存命中**：结束并重新启动应用，重新进入第一篇；HTTP 日志仅出现 `GET /articles/1.html 200`、`GET /img/photo.jpg 200`、`GET /img/missing.png 404`，**没有** `GET /img/test.png`，舞台正常渲染第一篇测试 PNG（`007_restart_disk_cache_render.png`）。
8. **稳定性**：整个复验过程应用进程保持存活（关闭/重启场景除外），运行日志仅有既有的 `xdg desktop settings` 缺失提示，无 panic / `RefCell` 报错。

## 5. 剩余项与风险

- 图片格式仍按 ADR-0018/`XY-PLAN-027 §6` 首期仅支持 PNG；JPEG/WebP 等不支持格式按验收要求显示中文占位，不伪造图片，后续扩展格式需另行评估解码依赖与限额。
- 桌面二进制完整单测与本地 debug 链接仍受 4 GiB 内存限制未执行；桌面 2 个块拆分单测仅做编译检查，跨页行为由单测代码与 GUI 实测共同覆盖，后续可在高内存主机补跑 `cargo test`。
- GUI 夹具以本地 HTTP（127.0.0.1，3208 bytes PNG 与约 3 KB 图片缓存）验证了下载/缓存/占位/切换/重启主路径；超大图限额、协议相对/`data:` URL 解码与真实公网源表现仅由提取单测和 `ImageAssetService` 既有测试覆盖，未单独做 GUI 压测。
- `96c6e67` 仅为独立桌面壳 `cargo fmt` 格式修正，`build-linux-011` 产物基于 `fce5c6c`；两者功能一致。该格式提交推送后的 `ci` 运行结果未在本机再次核验。
- 本次改动未新增依赖、未修改 `Cargo.lock` 与数据库 schema。