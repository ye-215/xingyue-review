# XY-IMPL-079：LINUX-005d Phase 2 订阅正文图片渲染与缓存复验记录 v1.0

- 日期：2026-12-30
- 范围：`LINUX-005d Phase 2` 订阅正文内嵌图片的 URL 提取、`ImageAssetPort` 下载/PNG 解码/缓存、订阅舞台文本/图片块渲染、失败与不支持格式中文占位、切文/关闭舞台取消与过期结果丢弃
- 依据：`XY-PLAN-027 §3.5.4`、`XY-IMPL-078`、`docs/test/evidence/linux-gui-20261230/01_issue_register.md`、`XY-TEST-005`
- 代码提交：
  - `fce5c6c feat(subscription): 实现订阅正文图片下载解码缓存与舞台块渲染`
  - `96c6e67 style(desktop): 补齐独立桌面壳 rustfmt 格式`（仅格式修正：`apps/reader-desktop` 内 `cargo fmt`，不改功能）
  - `47dd15b test(desktop): 修正订阅图片块与发现路由单测`（修正 `ci #76` 暴露的 3 个桌面单测期望）
  - `1da89e6 fix(desktop): 滚动模式书签摘录从当前偏移起取`（补充 Linux 实测发现的 `LINUX-006` 修复）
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

本地执行限制：桌面二进制完整 `cargo test` 与本地 debug 链接仍受 4 GiB 内存限制无法执行；本地只跑 `cd apps/reader-desktop && cargo check --tests --offline`（通过，仅既有 warnings）。GitHub Actions 侧：`ci #76`（run `52669880674`，commit `96c6e67`）失败 3 个桌面单测，修正提交 `47dd15b` 推送后的 `ci #77`（run `52674365684`）状态为 success，桌面壳单测步骤通过；`1da89e6` 的回归验证见 §6。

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
- `96c6e67` 仅为独立桌面壳 `cargo fmt` 格式修正，`build-linux-011` 产物基于 `fce5c6c`；两者功能一致。其推送后触发的 `ci #76` 因 3 个桌面单测期望值错误失败（`subscription_images` 2 项、`explore` 1 项），已由 `47dd15b` 修正，`ci #77` 通过。
- 本次改动未新增依赖、未修改 `Cargo.lock` 与数据库 schema。

## 6. 2026-12-30 补充：CI 修正与 XY-TEST-004 剩余项 Linux 实测

### 6.1 CI 失败修正与结果

- `ci #76`（run `52669880674`，commit `96c6e67`）失败摘录：独立桌面壳 `62 passed; 3 failed; 2 ignored`：
  1. `subscription_images::tests::page_blocks_split_text_and_keep_image_order`：测试文本无尾随文本且第二张图片 offset 写成 12（正确应为 11），输出仅 4 块而非 5 块；修正为 `"前文[图片：图0]后文[图片：图1]尾文"`、offset `11`，并断言第 5 块文本「尾文」。
  2. `subscription_images::tests::cross_page_placeholder_is_removed_without_showing_image`：`page_start=9` 落在正文索引 9（`]`）而非「第二页」起点，`page_text` 与章节切片不一致；改为 `page_start=6`（占位符内部）并直接从 `full` 取 `page_text`，断言仅输出一个文本块「第二页」。
  3. `explore::tests::route_target_accepts_legado_explore_formats_and_isolates_fixture`：`DataError::Source` 的 Display 自带 `content source error: ` 前缀；改为模式匹配 `Err(DataError::Source(message)) if message == "该源未配置发现入口"`。
- 修正提交 `47dd15b test(desktop): 修正订阅图片块与发现路由单测` 推送后，`ci #77`（run `52674365684`，commit `47dd15b`）状态 success（耗时 10m 52s）；本地因 4 GiB 内存仍只做 `cargo check --tests --offline` 与 `cargo fmt --check`，未宣称本地运行桌面单测。
- 按用户要求本轮不重新构建 Linux 版本；后续 GUI 复验继续使用现有 `build-linux-011` 产物。

### 6.2 其他待测项（XY-TEST-004 剩余项）Linux 实测

使用 `build-linux-011`（`/tmp/xy11build/xingyue-reader-desktop`）、隔离数据目录 `/tmp/xy13test/data`、Xvfb `:101` + openbox 运行，证据目录 `docs/test/evidence/linux-gui-20261230/xy-test-004/`：

| 测试项 | 操作 | 结果 |
|---|---|---|
| T-BG-01 四主题 | 阅读设置→阅读主题，依次切换米白/护眼/墨夜/豆沙 | 通过：四卡可选、选中态明确，背景即时变色并出现「已切换阅读主题：xxx」提示（`03_theme_eye.png`、`04_theme_night.png`、`05_theme_bean.png`） |
| T-BG-06 重启保留 | 切护眼后关闭重启，打开同书 | 通过：护眼背景保持（`23_theme_eye_saved.png`、`24_restart_persist_theme_spread.png`） |
| T-SET-01/02/03 视图模式 | 排版面板查看单页/双页与装饰按钮状态 | 通过：单页时隐藏页缝/边界禁用；切双页后启用并立即重排为双栏（`06_typography_single.png`、`07_spread_mode.png`） |
| T-SET-06 滚动模式 | 翻页模式→上下滚动 | 通过：进入连续滚动，底栏显示「本章 x% · 字符 a / b」，右侧滚动条出现（`09_scroll_mode.png`） |
| T-SET-09 双页重启持久化 | 双页状态重启应用 | 通过：重启打开同书仍双页，进度恢复为上次页码（`24_restart_persist_theme_spread.png`） |
| T-SPREAD-11 字号重排 | 双页下字号 17→19px 再还原 | 通过：19px 时正文重排为 1/5 屏（原 1/4 屏），还原 17px 后恢复（`08_spread_font19_reflow.png`） |
| T-SPREAD-06 翻页步进 | 双页点击右页翻到下一跨页 | 通过：1-2 页→3-4 页，底栏「第 3-4 / 4 页」 |
| T-INT-06 目录跳转 | 打开目录抽屉查看 3 章并跳回第 1 章 | 通过：目录显示「共 3 章」、正序/倒序与当前章高亮，点击第 1 章回章首（`11_toc_drawer.png`、`12_toc_jump_ch1.png`） |
| T-INT-07 搜索定位 | 搜索当前章关键词「5」 | 通过：跳转到「第一章 初见星阅 · 第 1 屏」，提示「已跳转到搜索结果」（`13_search_panel.png`、`14_search_jump_result.png`） |
| T-INT-10 菜单/浮层 | 打开三点阅读菜单、设置/主题/排版/翻页面板 | 通过：换源/刷新/替换净化/离线缓存/添加书签/重新分段(未提供)/日志均展示；浮层可开合（`02_settings.png`、`15_reader_menu.png`） |
| 滚动模式增量 | 第 1 章滚动 3 格 | 通过：正文前移，底栏「本章 23.0% · 字符 301 / 1310」，滚动条滑块随动（`10_scroll_partial_23pct.png`） |
| 选区与查词（滚动模式） | 长按正文 450ms 选中单字→查词 | 通过：选区高亮并出现「复制｜查词」操作条；查词浮层显示选中字「移」与「未配置启用的词典规则」引导，不改页码/进度/书签/缓存（`19_selection_bar.png`、`20_dictionary_popup.png`） |
| T-INT-05 书签（分页模式） | 双页第 3-4 页添加书签→切第 2 章→从书签跳回 | 通过：书签摘录为「偏移 742 · 第 13 段…」，跳回第一章第 3-4/4 页（`21_bookmark_page_mode.png`、`22_bookmark_page_jump_ok.png`） |
| T-INT-05 书签（滚动模式） | 滚动到 20.0%（偏移 262）添加书签→切章后从书签跳回 | **失败（LINUX-006）**：书签摘录错误记录为「偏移 262 · 第 1 段…」，点击提示「未找到书签摘录，已定位到章节开头」并回到 0.0%（`16_bookmark_added_scroll.png`、`17_bookmark_scroll_mismatch.png`、`18_bookmark_scroll_jump_failed.png`） |

### 6.3 新增缺陷 LINUX-006 与修复

- 编号/级别：`LINUX-006`，P1（滚动模式书签功能失效）。
- 根因：`apps/reader-desktop/src/bindings/bookmark.rs::on_toggle_bookmark` 的书签偏移取 `reader.offset()`（滚动模式为章内任意字符偏移，如 262），但摘录取 `reader.snapshot().page_text`（分页页起点文本，如第 1 段起点 0）；恢复时 `resolve_anchor_offset` 在偏移 ±200 字窗口匹配摘录，偏移 0 与 262 相差超过 200，匹配失败后按契约退回章首。
- 修复：`1da89e6 fix(desktop): 滚动模式书签摘录从当前偏移起取`，改为从 `reader.content().text` 按 `reader.offset()` 起取 60 字（无内容时回退 `page_text`），并新增 `bookmark_excerpt_starts_at_offset_not_page_start`、`bookmark_excerpt_falls_back_to_page_text_without_content` 两个桌面单测；`apps/reader-desktop` `cargo fmt --check`、`cargo check --tests --offline` 与根 `cargo fmt --all -- --check` 通过。
- 复验状态：**已修复·待下次 Linux 构建 GUI 复验**（本轮按用户要求不重建 Linux 版本，现有 `build-linux-011` 不含该提交）；`ci` 将验证编译与桌面单测。分页模式书签添加/跳转在同一构建上已验证通过，说明问题仅限滚动模式摘录起点。

### 6.4 本轮未覆盖 / 仍待测试

- `XY-TEST-004` 的 Windows 真机项（T-WIN 工作区/DPI/多显示器/任务栏/PE/WebView2）、T-BG-02 像素取色、T-SET-04/05/07/08/11/12、T-SPREAD-01/02/04/05/07/09/10/12/13/14、T-INT-01～04/08/09、T-REG-01～10 本轮未逐项执行；其中 T-SET-07/T-SPREAD-13 窄宽回退在 `XY-IMPL-075` 已有通过记录，不重复宣称。
- `LINUX-006` 的 GUI 复验需下一次 Linux 构建（或 Windows 真机）确认；本记录不宣称其 GUI 已通过。

## 7. 2026-12-30 第二轮：XY-TEST-004 双页视觉、选区与回归 Linux 补测

- 环境/构建：`build-linux-011`（`fce5c6c`）、`/tmp/xy11build/xingyue-reader-desktop`、`/tmp/xy13test/data`、Xvfb `:101` + openbox；按用户要求不重建 Linux 版本。新增证据归档 `docs/test/evidence/linux-gui-20261230/xy-test-004/25_*.png`～`49_*.png`（25 张）。
- 执行结果逐项表见 `XY-TEST-004 §13`，摘要：
  - 视觉与主题：四主题页内/壳底精确命中 canonical（米白 `#F5EFE3`、护眼 `#F2E8D5`、墨夜 `#121417`、豆沙 `#F0E2DC`）；主题卡色块一致；单页无两侧色差；双页隐藏页缝/边界及组合无旧底色残留（`25_*`～`29_*`）。
  - 双页布局：1050×660 下页宽约 486px、页缝 28px + 1px 中线；配对 2k/2k+1；7 页章末页仅左页、右页空白纸张，页码 `第 7 / 7 页 · 100.0%`；单双切换锚点保持；右页缓存原图正常；连续 10+5 次快翻无空白串帧；行距 1.60→2.75 重排为 7 页仍成对；双页下切主题布局不破（`25_*`、`31_*`～`38_*`）；字距/段距/缩进与双页切换字体未逐项（部分覆盖）。
  - 装饰与重置：隐藏页缝/边界独立、叠加、恢复均生效，文字坐标与页数不变；重置恢复单页/装饰禁用/17px/1.60/0.50/2 字缩进，重启保持默认（`26_*`、`27_*`、`30_*`）。
  - 交互：左/右页长按选区+查词分别命中「翻」「定」并显示未配置词典中文引导；左→右、右→左跨页拖选均钳制在起始页；翻页后选区清除；进度 50%/100% 合理；章末下一页不跨章不卡死、下一章按钮正常（`39_*`～`44_*`）。
  - 回归：50 次“下一页+下一章”无 panic，日志仅既有 xdg 警告；RSS 179,780→180,036 KB（+256 KB，另一轮前后均 179,012 KB）；冷启动首帧 589ms（窗口创建 472ms，`xdotool --onlyvisible` 14.7s 为窗口管理器检测延迟）；书架/发现/订阅/退出重启正常（`44_*`～`49_*`）。
- CI：`ci #78`（run `52677157052`，commit `75c9d06`）已完成并成功（8m 11s），覆盖 `1da89e6` 的桌面编译与单测；新文档提交 `2fcd814` 触发 `ci #79`，结果待确认。
- 本轮未发现需要修改业务代码的新缺陷；无代码提交。
- 未覆盖：`T-SPREAD-14`（示例书无图片/特殊字符）、`T-REG-07/08`、`T-SET-10/11/12`、全部 Windows 真机项；`LINUX-006` 仍待下次构建 GUI 复验。

## 8. 2026-12-30 第四轮：build-linux-012 新构建整体复测与 LINUX-006 关闭

- 构建：`linux-build #12`（tag `build-linux-012`，commit `0fedbf3`）success（8m 59s）；`ci #79` success（10m 27s）。产物 tar.gz SHA-256 `885864897b9b76b0b05f85d80d568f9badf9a80b7ebfb84398f2c3f4b3181dc3`，二进制 SHA-256 `379e2bcbaa2bccf1aa1024df38d3dc3e96c06150838f301ea4e93c5cee06c6d2`，built_at `2026-12-30T05:16:53Z`。
- 环境：Xvfb `:101` + openbox；数据目录 `/tmp/xy16test/data`（沿用第三轮夹具）；新增证据 `docs/test/evidence/linux-gui-20261230/xy-test-004/70_*.png`～`78_*.png`（9 张）；逐项记录见 `XY-TEST-005 §8`、`XY-TEST-004 §15`。
- 回归结果：启动书架 3 本书与旧数据迁移正常；《本地图片书》双页第 1–2/2 页内嵌 480×270 PNG 居中不裁切、右页续排；`special` 双页缺字方框与跨页续排正常、无 panic；滚动模式星阅示例书第三章偏移 455/1310（34.7%）显示正常。
- `LINUX-006` 复验通过：偏移 455 添加书签，DB 摘录从「第 8 段…」起取；书签列表显示「偏移 455 · 第 8 段…」；点击旧书签跳到第一章偏移 742，再点当前书签返回第三章偏移 455，无「未找到书签摘录」提示、未退回章首；退出重启约 537ms 恢复滚动阅读与偏移 455。
- 本轮无新增缺陷、无业务代码修改；`LINUX-006` 关闭。仍未覆盖：`T-SET-11`（可选故障注入）、外部字体导入、全部 Windows 真机/平台专属项。

## 9. 2026-12-30 第四轮补充：T-REG-11 网络书源导入（build-linux-012）

- 在 `build-linux-012`（`0fedbf3`）上使用全新隔离数据目录 `/tmp/xy17test/data` 与本地 HTTP 夹具 `http://127.0.0.1:8765` 完成网络书源导入补测：书源管理输入 `http://127.0.0.1:8765/source_net.json` 导入成功（`GET /source_net.json 200`，toast「导入完成：新增 1，更新 0，失败 0」，DB `book_sources` 1 条）；发现搜索（`/s?... 200`）→详情（`/book/1`、`/toc/1` 200）→加入书架（已写入 2 章）→阅读第一章（`/c/1 200`，正文与 480×270 PNG 内嵌图片 `/img/test.png 200` 正常显示、图片后段落完整）→下一章（`/c/2 200`，「第二章 网络续读」正常）。
- 新增 `XY-TEST-004 T-REG-11` 条目并回写 `XY-TEST-004 §16`、`XY-TEST-005 §9`；证据 `xy-test-004/79_*.png`～`87_*.png`（9 张）。
- 本轮无新增缺陷、无业务代码修改；`T-SET-11`、外部字体导入与全部 Windows 真机/平台专属项仍未覆盖。

## 10. 2026-12-30 第四轮补充（二）：在线书源全链路验收（发现分类 / 搜索 / 换源）

- 按用户列出的在线书源链路，在 `build-linux-012`（`0fedbf3`）新隔离数据目录 `/tmp/xy18test/data` 与本地 HTTP 夹具 `http://127.0.0.1:8766` 上补测：导入「网络发现源」「备用发现源」2 个启用书源（toast 新增 2，失败 0）。
- 发现链：发现页列源→点击「网络发现源」出现「玄幻/言情」分类→点「玄幻」`/a/explore/xuanhuan/1 200` 得《网络验收书》《玄幻同源书》→详情 `/a/book/1`、`/a/toc/1 200`→加入书架「已写入 2 章」→阅读 `/a/c/1 200`→目录抽屉两章并跳转 `/a/c/2 200`→下一章切至第二章正常。
- 搜索链：发现搜索 `/a/s`、`/b/s` 200 得 3 条结果→选《搜索验收书》`/a/book/9`、`/a/toc/9` 200→加入书架→阅读 `/a/c/91 200`→下一章 `/a/c/92 200` 正常。
- 换源链：阅读菜单→换源→候选「备用发现源」→切换请求 `/b/book/1`、`/b/toc/1`、`/b/c/2 200`→toast「已换源至『备用发现源』，共 2 章，进度已保留」；页面保留第 2 章并显示「换源后的新正文：来自备用发现源的第二章…」；DB 同名书仍 1 条，`source_key`/`book_url`/`toc_url` 原地更新为 `/b`，章节目录替换为 `/b/c/*`，`read_progress` 保留 chapter_index=1。
- 新增 `XY-TEST-004 T-REG-12/13/14`，同步 `XY-TEST-004 §17`、`XY-TEST-005 §10`、`01_issue_register.md`；证据 `xy-test-004/88_*.png`～`104_*.png`（17 张）；清单口径 7 组 75 项。
- 本轮无新增缺陷、无业务代码修改；`T-SET-11`、外部字体导入与全部 Windows 真机/平台专属项仍未覆盖。
