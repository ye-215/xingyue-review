# XY-IMPL-078：Linux 桌面 GUI 实测问题修复与复验记录 v1.0

- 日期：2026-12-30
- 范围：`LINUX-001`～`LINUX-005`（含 `LINUX-005d` Phase 1）修复、自动化验证与 GitHub Linux 构建 GUI 复验
- 依据：`XY-PLAN-027`、`docs/test/evidence/linux-gui-20261230/01_issue_register.md`、`XY-TEST-005`
- 代码提交：
  - `181dd02 fix(desktop): 修复 Linux GUI 实测的封面、发现、维护页与订阅缺陷`
  - `8622b62 fix(desktop): 维护页 ScrollView 使用无条件内容栈修复滚动`（`LINUX-004` 复验失败后的追加修复）
- 构建产物：
  - `build-linux-009`：run `52653595324`，commit `181dd02`，`built_at_utc: 2026-12-30T01:29:00Z`；tar SHA-256 `4af3ec70dca0f0971872e8a97f4050e9c19a353b2d0216df5352c1074dae0dd9`，可执行文件 SHA-256 `4bc4ccf6823e4084651362d1d4deb801f88b95f0e7262d698ecf0d1a70eb47a4`
  - `build-linux-010`：run `52659285331`，commit `8622b62`，`built_at_utc: 2026-12-30T02:11:17Z`；tar SHA-256 `8e368436ffa770094a1170a0c0ddd9bf814674f136760b7e5d5ff3adbeafd980`，可执行文件 SHA-256 `86489127c9efad0822c2b4417aaa4d779edb6387600775a6108c9ecf2c8daad3`
- 状态：`LINUX-001`、`LINUX-002`、`LINUX-003`、`LINUX-004`、`LINUX-005a/b/c` 已修复并通过 Linux GUI 复验；`LINUX-005d` Phase 1 已修复并通过 GUI 复验，Phase 2（图片下载/解码/渲染）未实施，保持待后续阶段

## 1. 修复结果总览

| 问题 | 实现位置 | 复验结论 |
|---|---|---|
| LINUX-001 远程封面返回书架 panic | `apps/reader-desktop/src/bindings/cover_surface.rs` | 通过：远程封面首次加载、返回书架、带缓存重启均无 panic |
| LINUX-002 标准 `exploreUrl` 不可用 | `apps/reader-desktop/src/composition/native_source/explore.rs` | 通过：`名称::url` 分类可见、可进入书单；空 `exploreUrl` 仍提示未配置 |
| LINUX-003 维护页分类点击无反应 | `apps/reader-desktop/ui/app.slint` | 通过：宽屏/760 宽窄屏均可切换「数据与存储」与「设置与维护」 |
| LINUX-004 维护页滚动失效 | `apps/reader-desktop/ui/pages/MaintenancePage.slint` | 通过（`8622b62`）：1280×950 滚轮到最底「功能入口」可见；760 窄屏切换与滚动正常 |
| LINUX-005a 加载完成残留提示 | `apps/reader-desktop/src/bindings/subscription/subscription_reader.rs` | 通过：文章加载完成后不再显示「正在加载正文…」 |
| LINUX-005b 舞台眉题占位文案 | `apps/reader-desktop/ui/pages/SubscriptionStagePage.slint` | 通过：文章舞台显示「文章阅读」 |
| LINUX-005c 来源名为 feed URL | `xy-reader-model` / `xy-reader-net` / `xy-reader-app` / `xy-reader-store` / 桌面订阅绑定 | 通过：刷新后源名回填为「星阅测试订阅源」，卡片/详情/舞台均显示来源名；自定义名保护有自动测试 |
| LINUX-005d 正文 `<img>` 静默丢失 | `crates/xy-reader-net/src/feed/article.rs`、`feed/html.rs` | Phase 1 通过：正文出现 `[图片：测试图片]` 文本占位；Phase 2 未实施 |

## 2. 代码改动明细

### 2.1 LINUX-001：封面探测借用冲突

- 文件：`apps/reader-desktop/src/bindings/cover_surface.rs::finish_cover_probe`
- 改动：把带 fingerprint 成功分支中的 `state.borrow_mut()` 收敛到独立块 `{ ... }`，确保守卫在调用 `refresh_current_cover_surface(state, window)` 前释放，消除 `RefCell already mutably borrowed`。
- 边界：失败分支与无 fingerprint 分支逻辑保持不变。

### 2.2 LINUX-002：发现路由口径

- 文件：`apps/reader-desktop/src/composition/native_source/explore.rs`
- 改动：拆出纯函数 `route_target(explore_url)`：仅 `fixture://` 走夹具，空值返回「该源未配置发现入口」，其余非空 `exploreUrl`（JSON、`名称::url`、`@js:`、`<js>`、http(s)）统一走 `NativeExploreSource`。
- 测试：文件内新增 `#[cfg(test)]` 覆盖 fixture、空值、标准分类文本和 http(s) 路由。

### 2.3 LINUX-003：维护页分类绑定

- 文件：`apps/reader-desktop/ui/app.slint`
- 改动：`MaintenancePage` 绑定补上 `set-category(index) => { MaintenanceUi.set-maintenance-category(index); }`；为保持 `app.slint=759` 行门禁，删除该处一个空白行。

### 2.4 LINUX-004：维护页滚动布局

- 文件：`apps/reader-desktop/ui/pages/MaintenancePage.slint`
- 首轮改动（`181dd02`）：删除手工 `scroll-height`；内层 `VerticalLayout` 设满宽高；主区 `HorizontalLayout` 与 `ScrollView` 改 `vertical-stretch: 1`；左栏去掉固定高度。
- 首轮 GUI 复验发现的残留问题：在 `build-linux-009`（1280×950）下鼠标滚轮仍不能滚动设置与维护页右栏；原因继续定位为条件布局直接作为 `ScrollView` 内容时未参与滚动高度计算。
- 追加修复（`8622b62`）：在 `ScrollView` 内先放无条件 `VerticalLayout { spacing: 0; ... }` 作为内容栈，再将「设置与维护」「数据与存储」两个条件 `VerticalLayout` 放入内容栈，并把二者设为 `vertical-stretch: 0`；`build-linux-010` GUI 复验滚动恢复。

### 2.5 LINUX-005a：文章加载提示清理

- 文件：`apps/reader-desktop/src/bindings/subscription/subscription_reader.rs`
- 改动：`ArticleReady` 与 `MediaReady` 分支补 `ui.set_sub_message("".into())`；`Error` 保留安全错误文案，`Loading` 保留加载提示。

### 2.6 LINUX-005b：舞台眉题

- 文件：`apps/reader-desktop/ui/pages/SubscriptionStagePage.slint`
- 改动：文章舞台眉题由硬编码「文章阅读占位」改为 `text: root.kind-label`；文章态显示「文章阅读」。

### 2.7 LINUX-005c：来源名回填

- 模型端口：
  - `crates/xy-reader-model/src/subscription/mod.rs`：新增 `FetchedFeed { title, articles }`。
  - `crates/xy-reader-model/src/subscription/ports/feed_fetch_port.rs`：`FeedFetchPort` 增加带默认实现的 `fetch_feed`，兼容现有实现。
- 网络与路由：
  - `crates/xy-reader-net/src/feed/fetch.rs`：`RealFeedFetch` 回传 `ParsedFeed.title`。
  - `crates/xy-reader-store/src/subscription/feed_fixture.rs`：`FixtureFeedFetch` 返回「星阅夹具订阅」。
  - `crates/xy-reader-app/src/feed_router.rs`：`CompositeFeedFetch` 透传 `fetch_feed` 结果。
- 刷新用例：
  - `crates/xy-reader-app/src/subscription/usecases/refresh_subscription.rs`：刷新成功后按 trim、最多 120 字符回填来源名；回填失败仅 `eprintln`，不影响刷新结果。
- 仓储：
  - `crates/xy-reader-model/src/subscription/ports/subscription_repository.rs`、`crates/xy-reader-store/src/subscription/repository/subscription_repository.rs`、`crates/xy-reader-store/src/subscription/source/subscription_store.rs`、`crates/xy-reader-store/src/database/stores/subscription_store.rs`：新增 `backfill_source_name_if_default`；SQL 仅当 `TRIM(name)='' OR TRIM(name)=TRIM(source_url)` 时更新 `name`，不覆盖用户自定义名，不改表结构。
- 桌面投影与回调顺序：
  - `apps/reader-desktop/src/bindings/subscription.rs`：刷新后同步更新 `sub_active_source_name` 与 `ui.set_sub_active_source`；刷新回调改为先 `refresh_subscription_sources` 再 `refresh_subscription_articles`，确保卡片/详情 meta 立即使用新来源名。

### 2.8 LINUX-005d：Phase 1 图片文本占位（与计划的差异）

- 文件：
  - `crates/xy-reader-net/src/feed/article.rs`：`strip_noise_blocks` 保留非噪声区 `<img>` 标签；`extract_article_text` 改用带占位的转换并支持纯图片正文候选块。
  - `crates/xy-reader-net/src/feed/html.rs`：新增 `html_to_text_with_image_placeholders` 及私有 `replace_images_with_placeholders`、`find_tag_end`、`extract_attr`；按顺序输出 `[图片]` 或 `[图片：alt]`（alt 缺失回退 title，压空白、截 80 字符、清理 `<`/`>`，不输出图片地址）。
- 与 `XY-PLAN-027 §3.5.4` 的差异：计划 Phase 1 写的「HTML 块抽取 + 图片 URL 规范化 + 块级读取/渲染」本轮未实施；实际落地为纯文本 `[图片]`/`[图片：alt]` 占位，满足「不静默丢图」止血目标。Phase 2 的下载、解码、缓存、舞台图片渲染仍待后续独立阶段。

## 3. 自动化验证

实际执行命令与结果：

| 检查项 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过 |
| `python3 tools/ui_gate.py` | 通过：`app.slint=759 行; errors=0 warnings=0` |
| `python3 tools/engine_gate.py` | 通过：v1.6，members=15，target_crates=11/11，errors=0 warnings=0 |
| `cd apps/reader-desktop && cargo check --offline && cargo check --tests --offline` | 通过（Slint 编译通过；仅既有 warnings） |
| `cargo test -p xy-reader-net --test feed_article --offline` | 5 passed（含新增 `extraction_keeps_explicit_image_placeholders_in_order`） |
| `cargo test -p xy-reader-net --test feed_fetch --offline` | 5 passed（含新增 `fetch_feed_returns_channel_title_for_source_name_backfill`） |
| `cargo test -p xy-reader-app --test d_subscription --test d_subscription_source_name --offline` | 2 passed + 1 passed（默认来源名回填为「星阅夹具订阅」；自定义名「我的自定义订阅」不被覆盖） |
| `cargo test -p xy-reader-store --lib --offline` | 35 passed |
| `cargo test -p xy-reader-app --lib --offline` | 41 passed |

未运行项：桌面二进制完整 `cargo test`/本地 debug 链接受 4 GiB 内存限制（本地 debug build 尝试在链接阶段因内存压力停止，已清理进程），故桌面逻辑以 `cargo check --tests` + GitHub Linux release 构建 + GUI 实测覆盖；不宣称桌面单测已全量运行。

## 4. GitHub Linux 构建与 GUI 复验过程

复验环境：Xvfb + openbox，软件渲染（`LIBGL_ALWAYS_SOFTWARE=1`）；本地 HTTP 夹具复用 `/tmp/xy8test/www`（`cover.png`、`feed.xml` 标题「星阅测试订阅源」、`/articles/1.html` 含 `<img src="/img/test.png" alt="测试图片">`），并新增 `/source_std_explore.json`（`exploreUrl` 为 `玄幻::/list/1.html\n都市::/list/2.html`）。测试数据从上一轮 DB 复制到 `/tmp/xy9test/data`、`/tmp/xy10test/data`；截图归档至 `docs/test/evidence/linux-gui-20261230/xy-impl-078/`。

### 4.1 `build-linux-009`（`181dd02`）复验

1. **LINUX-001**
   - 将测试书 `cover_url` 设为 `http://127.0.0.1:8765/img/cover.png`，本地封面缓存为空；启动后书架显示远程封面且进程存活，封面缓存文件生成（`001_remote_cover_first_launch.png`）。
   - 从书架打开书籍进入阅读页，再返回书架，进程存活，无 panic 日志（`002_remote_cover_back_to_shelf.png`）。
   - 关闭进程后带同一缓存重启，书架正常显示封面并保持运行（`003_restart_with_cached_cover.png`）。
2. **LINUX-002**
   - 通过书源管理「导入书源」输入 URL 导入标准 `exploreUrl` 测试源（导入成功，源列表出现「标准发现源」）。
   - 发现页选中「标准发现源」后显示「玄幻」「都市」分类胶囊；点击「玄幻」发出 `/list/1.html` 请求并显示书籍列表「标准测试书」，空错误条未出现（`004_std_explore_categories.png`、`005_std_explore_books.png`）。
   - 选中未配置 `exploreUrl` 的「测试书源01」提示「该源未配置发现入口」（`006_empty_explore_error.png`）。
3. **LINUX-005a/b/d（Phase 1）**
   - 订阅页点击刷新后，打开「测试文章一：订阅正文拉取」，舞台显示眉题「文章阅读」、正文含 `[图片：测试图片]` 占位，且不再显示「正在加载正文…」；该状态在 `build-linux-010` 上再次截图确认（`011_article_ready_placeholder.png`）。
   - 同一文章页在空 `sub_message` 下正常显示标题、来源「星阅测试订阅源 · 文章」和翻页栏。
4. **LINUX-005c**
   - 刷新前 DB `subscription_sources.name` 为 `http://127.0.0.1:8765/feed.xml`；点击订阅页刷新按钮后 DB 变为「星阅测试订阅源」，页面头部、左栏、卡片 meta 与文章详情均显示「星阅测试订阅源」（见 `010_subscription_source_name.png`，`build-linux-010` 复验状态一致）。
5. **LINUX-003 / LINUX-004（首轮失败记录）**
   - 在 build-009 宽屏维护页点击「数据与存储」可切换到存储面板（LINUX-003 通过）；但滚轮在右栏多次滚动无位移，底部「功能入口」仍被裁切，判定 LINUX-004 首轮修复未通过，转入上面的 `8622b62` 追加修复。

### 4.2 `build-linux-010`（`8622b62`）复验

1. **LINUX-004**：1280×950 进入「设置与维护」，在右栏滚轮下滚后可见底部「诊断」「备份与恢复」「功能入口（书签/阅读记录/替换净化/TXT 目录/词典）」且右侧滚动条可见（`007_maintenance_scrolled_bottom.png`）；窗口缩至 760 宽后切换「数据与存储」正常显示存储面板，滚动与布局无裁切（`008_maintenance_narrow_760.png`、`009_maintenance_narrow_storage.png`）。
2. **LINUX-003**：宽屏与 760 窄屏下「设置与维护 ↔ 数据与存储」均可切换。
3. **回归核对**：带缓存封面启动与进程存活正常；订阅页来源名仍为「星阅测试订阅源」（`010_subscription_source_name.png`）；文章正文占位、眉题与加载提示清理保持通过（`011_article_ready_placeholder.png`）。
4. 运行日志仅有 `xdg desktop settings` 缺失提示，无 panic / RefCell 报错。

## 5. 剩余项与风险

- `LINUX-005d` Phase 2：订阅正文图片下载、解码、缓存与舞台渲染未实施；当前仅文本占位，需后续按 `XY-PLAN-027 §3.5.4` 独立阶段推进，不将其宣称完成。
- 桌面完整单测/本地 GUI 运行受 4 GiB 内存限制，未在本机执行；GUI 复验依赖 GitHub release 产物。
- 系统文件选择器（无 `xdg-desktop-portal`/D-Bus）、Windows 专属项与 `XY-PLAN-025 Phase 5` 性能/内存独立基准仍按 `XY-TEST-005 §4.1` 保留为环境受限项，不在本次修复范围。
- 本次改动未新增依赖、未改 `Cargo.lock`、未改数据库 schema。