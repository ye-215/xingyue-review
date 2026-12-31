# XY-TEST-005：GitHub Linux 构建桌面 GUI 实测记录（WIN / CHAIN / XY-PLAN-025 / 026 / 替换净化）v1.0

| 项 | 内容 |
| --- | --- |
| 日期 | 2026-12-30 |
| 目的 | 对 2026-12-28 Windows 真机测试（`WIN-001`～`WIN-010`）之后完成的修复任务，用 GitHub Actions 编译的 Linux 桌面版逐项做 GUI 实测，并把操作过程、结果与证据记入文档 |
| 被测产物 | `linux-build` run `52601712775`（`build-linux-008`） |
| 源码提交 | `31cf5b2b21c6f55470b34982c4b65ef1f82303e9`（`31cf5b2`，分支 `task/windows-build-plan026-20261230`） |
| 仓库基线 | 文档基线 `36821ba`；本记录新增前工作区干净 |
| 修复方案 | [`XY-PLAN-027`](../plan/XY-PLAN-027_Linux桌面GUI实测问题修复方案_v1.0.md)、[`问题登记`](evidence/linux-gui-20261230/01_issue_register.md) |
| 结论 | 初始轮确认 **1 个 P0 崩溃**、**2 个维护页交互缺陷**、**WIN-005 发现路由缺陷**、**订阅文章 4 项缺陷**；后续修复已通过 `build-linux-009/010/011` GUI 复验（`LINUX-001`～`005d` 全部关闭，见 §4.2 与 `XY-IMPL-079`）；2026-12-30 补充实测 `XY-TEST-004` 剩余 Linux 可测项，新增 **LINUX-006（滚动模式书签摘录起点错误）**，已由 `1da89e6` 修复、待下次构建复验（见 §5）；Windows 专属项与系统文件选择器项仍受平台/环境限制未完成真机复验 |

## 1. 环境与产物

### 1.1 构建产物

| 文件 | 取值 |
| --- | --- |
| 下载基址 | `https://github.com/ye-215/xingyue-review/releases/download/linux-build-latest/xingyue-reader-desktop-linux-x86_64.tar.gz` |
| tar 包 SHA-256 | `9c455a484a25b4a8620d3b10ea35edfaede3dc9ea683e3007a120c8a0ba9cee7` |
| 二进制 SHA-256 | `54869120d265a87cee1efd2449f7c4e96ea82cfcc383c0efaba4f83346307d9f` |
| VERSION | `commit: 31cf5b2b21c6f55470b34982c4b65ef1f82303e9`，`built_at_utc: 2026-12-29T20:05:50Z` |
| 二进制形态 | ELF 64-bit x86-64，BuildID `043c50114700edd5de211e412a3f9659fac2242a`，stripped |

### 1.2 运行环境与测试夹具

- 云主机 Linux（Debian/Ubuntu 用户目录 `user`），Xvfb 虚拟显示。
- 主测试显示 `DISPLAY=:99`，软件渲染 `LIBGL_ALWAYS_SOFTWARE=1`，主窗口 `1280×950`；为了验证常规窗口首屏以下的维护页控件，另开 `DISPLAY=:100`（`1400×2400`）并把窗口缩放至 `1300×2200`。
- 独立测试数据目录：`XINGYUE_DATA_DIR=/tmp/xy8test/data`，数据库 `/tmp/xy8test/data/reader-desktop.db`。
- 本地 HTTP 夹具服务：`python3 -m http.server 8765 --bind 127.0.0.1`，根目录 `/tmp/xy8test/www`；日志 `/tmp/xy8test/http.log`。
- 夹具包含：RSS `feed.xml`、文章页 `articles/1.html`（含 `<img>`）、`articles/2.html`、图片 `img/test.png`（480×270）、封面 `img/cover.png`（240×360）、本地图片书源 `source2.json`、搜索/详情/目录/章节页（`chapters/1.html` 带正文与图片）、未知键源 `source_unknown.json`。
- 证据目录：`docs/test/evidence/linux-gui-20261230/`（从 `/tmp/xy8test/shots/` 复制关键截图、崩溃日志 `cover_panic_run3.log`、诊断导出 `diagnostic_report.txt`）。

### 1.3 环境限制（影响结论口径）

1. 本 VM 为无桌面会话的 Xvfb，缺少 `xdg-desktop-portal` / D-Bus 文件选择器，`rfd` 系统文件对话框打不开：书源导入「选择文件」提示「无法打开系统文件选择器，请检查系统组件或手动输入路径」；WebView2 辅助「安装组件…」提示「无法打开文件选择器，请稍后重试」。因此所有依赖系统文件选择器的路径本轮只能记录为**环境受限·未验证**，不据此判产品失败（见 `121_crop.png`、`104_webview_install.png`）。
2. Linux GUI 不能覆盖 Windows 专属行为（如 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` 的控制台隐藏效果、Windows WebView2 运行时安装/启动）。
3. 初始实测轮只做实测，不修改代码；当时缺陷状态均为“已实测确认·待修复”。后续修复与复验见 `XY-IMPL-078` 与本记录 §4.2。

## 2. 自 2026-12-28 Windows 真机测试以来的任务清单与实测总览

任务清单依据仓库 `2026-12-28 20:00` 之后提交与 `XY-PLAN-022/023/025/026`、`XY-IMPL-075/076/077` 整理。状态说明：✅通过；❌实测失败/缺陷；🟡部分通过或环境受限；⚪不适用/未独立验证。

| 任务 | 内容 | 本轮 Linux GUI 实测 | 状态 |
| --- | --- | --- | --- |
| WIN-001 | Windows release 隐藏控制台（GUI subsystem） | 源码静态确认 `main.rs:6` 已含 `windows_subsystem` 属性；Linux 下不适用 | ⚪不适用（Linux） |
| WIN-002 | 全应用矢量图标替代缺字图标 | 书架侧栏、书架头部、账户菜单、阅读页工具栏图标均为矢量图形，无方框 | ✅ |
| WIN-003 | 阅读页返回按钮回到书架 | 阅读页左上返回一次即回书架，不残留在中间页 | ✅ |
| WIN-004 | 发现页左栏书源列表滚动 | 30 个源左栏滚轮滚动到底，可见最后一个源 | ✅ |
| WIN-005 | 发现页真实书源适配器 | 入口仍受 `exploreUrl` 路由限制：非 `http(s)://`/`fixture://` 的标准 Legado `exploreUrl` 报「不支持的发现地址」 | ❌缺陷（未修） |
| WIN-006 | 书架搜索进入独立搜索页 | 书架搜索提交后进入独立搜索页并显示关键字/结果区 | ✅ |
| WIN-007 | 书源导入支持粘贴 JSON/URL/文件 | 粘贴 30 源 JSON 导入成功；URL 导入成功；未知嵌套键源导入成功；文件选择受环境限制 | 🟡（文件选择环境受限） |
| WIN-008 | 书源详情右栏校验区下移 | 右栏正文规则/校验区排布正常，保存按钮在表单内可点击 | ✅ |
| WIN-009 | 书源管理六页签规则表单/保存/校验 | 基本/搜索/发现/详情/目录/正文六页签均渲染并回填规则；规则保存成功；分类与规则校验提示正常 | ✅ |
| WIN-010 | 内置字体下载与应用 | 阅读设置→字体，下载「思源宋体」成功并即时应用到正文，`fonts.json`/DB 持久化 | ✅ |
| CHAIN-01 | 订阅文章真实正文抽取 | RSS 刷新 2 条、进入文章页真实请求 `/articles/1.html 200` 并渲染正文；存在 4 项 UI/解析缺陷 | 🟡有缺陷 |
| CHAIN-02 | 远程封面下载/缓存/显示 | 下载并写入封面磁盘缓存后应用直接崩溃（P0） | ❌崩溃 |
| CHAIN-03 | 文件工具端口（选择文本文件/保存/目录/备份对话框） | 书源导入文件选择器因无 portal 打不开；备份/诊断采用自动落盘路径可验证；系统对话框路径未验证 | 🟡环境受限 |
| CHAIN-04 | 网络代理设置与诊断 | 跟随系统→手动代理保存成功并写 DB；切回系统保存并重启后仍为系统；诊断报告可导出 | ✅ |
| CHAIN-05 | 阅读页内嵌图片与资源规则 | 本地书源章节中 `<img>` 正常下载、缓存并居中显示在正文段落之间 | ✅ |
| XY-PLAN-025 Phase 0–4 | 数据根、单层正文缓存、自动/手动缓存、换源/删书/目录刷新语义 | 自动测试已覆盖；本轮 GUI 验证离线缓存浮层 3/3 100%、缓存清理后重开章节回源、维护页缓存概览/清理 | 🟡GUI 部分覆盖 |
| XY-PLAN-025 Phase 5 | 位图/几何/内存预算、TXT 流式与 BOM、相邻章预排、页图复用 | 仅自动化测试/实现记录覆盖，本轮无 GUI 可观测指标，未做性能独立复验 | ⚪未独立 GUI 复验 |
| XY-PLAN-025 Phase 6 | 缓存 UI 子页、离线浮层、数据与存储 | 离线浮层与缓存概览/清理通过；维护页分类切换与常规窗滚动失败（见缺陷） | 🟡有缺陷 |
| XY-PLAN-026 | 桌面窗口尺寸/阅读背景/双页视图 | 1280×950 双页、隐藏页缝/边框；缩至 780×800 回退单栏且 DB 仍保存双页设置；拉回后自动恢复双页 | ✅ |
| 替换净化 fancy/多行 | fancy 回溯规则与多行替换输入、换行保存 | 新建 lookbehind/lookahead 规则，替换框输入两行；DB 保存真实 `\n`；阅读页按替换后换行展示，`ABC` 不误匹配 | ✅ |
| 书源规则未知嵌套键保留 | 规则对象中未知嵌套键保存不丢 | URL 导入含 `ruleBookInfo.customMeta` 的源成功，DB `rule_book_info_json` 保留 `customMeta` | ✅ |
| CI/构建链路 | Linux 构建依赖、固定 Ubuntu 22.04、路径过滤、按需触发、并发取消、Noto CJK 字体、fmt/test 摘要、Cargo.lock 同步、多行替换修复 | 本轮使用 `linux-build-008` 成功产物完成实测；`ci #69` 等在构建记录中已通过 | ✅（使用结果验证） |

## 3. 详细实测过程与结果

> 截图均位于 `docs/test/evidence/linux-gui-20261230/`，文档内以文件名引用。

### 3.1 启动与书架（WIN-002 / WIN-006）

1. 以 `LIBGL_ALWAYS_SOFTWARE=1 XINGYUE_DATA_DIR=/tmp/xy8test/data DISPLAY=:99 /tmp/xy8build/xingyue-reader-desktop` 启动 release 二进制，窗口正常打开至书架。
2. 书架侧栏「书架/发现/订阅/首页」、顶部搜索/更多、头像图标均为矢量绘制，无缺字方框（`01_shelf.png`、`03_account_menu.png`）。
3. 点击书架搜索图标进入独立搜索页，输入并提交后显示搜索页（`02_win006_search_enter.png`）。
4. 结论：WIN-002、WIN-006 通过。

### 3.2 发现页与书源管理（WIN-004 / WIN-005 / WIN-007 / WIN-008 / WIN-009）

1. 进入发现页，左栏显示 30 个本地导入源；在左栏使用滚轮向下滚动到底，末条可见（`13_win004_discover_scrolled.png`）。WIN-004 通过。
2. 发现页选择带真实 `exploreUrl` 的 Legado 源触发发现分类时，未进入真实发现列表；代码核对：
   - `apps/reader-desktop/src/composition/native_source/explore.rs` 的 `CompositeExploreSource::route` 要求 `source.explore_url` 以 `fixture://` 或 `http(s)://` 开头，否则报「不支持的发现地址」；
   - `crates/xy-reader-source/src/pipeline/search.rs::explore_categories` 实际把 `exploreUrl` 当作分类 JSON/`名称::url`/`@js:` 文本解析。真实 Legado 源的 `exploreUrl` 通常不是 URL。
   - 证据 `15_win005_explore_categories.png`。结论：WIN-005 ❌缺陷，未修复。
3. 账户菜单→书源管理：粘贴 30 源 JSON 导入成功，列表 30 源（`07_win007_imported30.png`、`09_win009_search_tab.png`、`11_win009_saved.png`）；URL 导入也成功。
4. 通过 URL 导入新增夹具 `source_unknown.json`（含顶层字段 `customFlag`、`ruleBookInfo.customMeta`）：HTTP 日志出现 `GET /source_unknown.json 200`，界面 toast「导入完成：新增1，更新0，失败0」，源总数 31→32（`120_unknown_imported.png`）。DB 检查 `rule_book_info_json` 为 `{"customMeta":{"x":1},"name":"class.title@text"}`，未知嵌套键 `customMeta` 保留；顶层非模型字段 `customFlag` 按导入适配器口径不保留（只解析显式字段与 `extra`）。
5. 书源导入弹窗点击「选择文件」：出现红色提示「无法打开系统文件选择器，请检查系统组件或手动输入路径」（`121_crop.png`），为 VM 缺 portal 导致，文件选择路径未验证。
6. 打开「本地图片源」详情：
   - 右栏六页签「基本/搜索/发现/详情/目录/正文」均能切换；
   - 详情页预填 `class.title@text` 等规则，目录页预填 `class.chapter`/`tag.a@text`/`tag.a@href`，正文页预填 `class.content@html`；发现页为空规则字段并显示校验标签「搜索✓ 详情✓ 目录✓ 正文✓ 发现部分」（`115_detail_crop.png`、`115_discover_crop.png`、`115_toc_crop.png`、`115_content_crop.png`）；
   - WIN-008 右栏校验区布局正常；WIN-009 六页签与保存、校验通过。
7. 结论：WIN-004、WIN-008、WIN-009 通过；WIN-007 主路径（JSON/URL）通过、文件选择环境受限；WIN-005 失败。

### 3.3 阅读页、字体与双页视图（WIN-003 / WIN-010 / XY-PLAN-026）

1. 从书架打开示例书进入阅读页，顶栏返回箭头点击一次即回到书架（`18_win003_back_to_shelf.png`）。WIN-003 通过。
2. 阅读设置中切到字体页，点击「思源宋体」下载：数秒后 toast「已下载并应用字体『思源宋体』」，列表显示「使用中/已下载·当前正文字体」，正文立即切换为衬线宋体；`/tmp/xy8test/data/fonts.json` 记录 `active_font="builtin:source-han-serif-cn"`、sha256 `3754ea66…`、大小 11,626,108、文件 `SourceHanSerifCN-Regular.otf`；DB `reader.settings.font_family="builtin:source-han-serif-cn"`（`62_font_downloading.png`）。WIN-010 通过。
3. XY-PLAN-026：
   - `1280×950` 下阅读页为双页两栏，隐藏页缝/边框生效（`22_plan026_double.png`、`23_plan026_hidden_decor.png`）；
   - 窗口缩到 `780×800` 后自动变单栏，DB 仍为 `view_mode:"double"`、`hide_page_seam:true`、`hide_page_border:true`（`63_plan026_narrow780.png`、`64_plan026_narrow_reader.png`）；
   - 再拉回 `1280×950` 自动恢复双页（`65_plan026_widen_restore.png`）。结论：通过。

### 3.4 缓存 UI 与离线浮层（XY-PLAN-025 Phase 6 相关）

1. 阅读页打开离线缓存浮层，选择范围/起止章并启动缓存（`26_cache_overlay.png`）；状态显示 3/3 100%（前序截图 26–27；本轮记录）。
2. 缓存页显示缓存任务与条目状态（`28_cache_page.png`）。
3. 随后维护页实测缓存概览与清理（见 3.9）：清理章节缓存 4 条释放 12.1 KB；清理全部缓存 2 条释放 5.8 KB；再次打开本地图片书时重新请求 `/chapters/1.html` 与 `/img/test.png`（HTTP 日志 08:24:24），说明缓存清空后回源正常。

### 3.5 CHAIN-04 代理设置与持久化

1. 维护页网络代理：当前「跟随系统」；切到「手动代理」，输入 `http://127.0.0.1:7890`，点击保存（错误提示出现时保存按钮位置下移，坐标以界面为准），界面提示「网络代理设置已保存」「当前：手动代理 http://127.0.0.1:7890」（`40_chain04_saved_ok.png`）。
2. DB `app_settings` 的 `network.settings`：
   `{"version":1,"proxy_mode":"manual","manual_proxy_url":"http://127.0.0.1:7890","browser_assist_enabled":false}`。
3. 切回「跟随系统」保存，DB 为 `proxy_mode:"system"`（`41_restore_system.png`）；重启应用后仍显示跟随系统代理（`93_tall_maintenance.png`）。结论：通过。

### 3.6 CHAIN-05 阅读页内嵌图片

1. 构造本地图片源（`source_url=http://127.0.0.1:8765`，`ruleContent={"content":"class.content@html","title":"class.ctitle@text"}`，`searchUrl=/search.html?kw={{key}}`），搜索「图片」得到《本地图片书》，加入书架并打开。
2. 章节 `/chapters/1.html` 含正文与 `<img src="/img/test.png"/>`；HTTP 日志出现 `GET /chapters/1.html 200` 与 `GET /img/test.png 200`；阅读页正文中真实显示 PNG（480×270 居中、不超内容区），缓存写入 `/tmp/xy8test/data/cache/images/b835e196…6ae0f.b64`（4068 B），章节缓存 `chapters/5cf09bce…1493.txt`（1180 B）（`83_reader_img_ch1.png`）。
3. 注意：初次夹具正文不足 50 字阈值时书架提示「打开书籍失败：本地图片源：页面解析失败」，补足正文后正常，非图片链路问题。
4. 清理全部缓存后再次打开该书，正文与图片重新请求并正常显示（`111_reader_after_replace.png` 中图片仍在）。结论：通过。

### 3.7 CHAIN-01 订阅文章正文（真实抓取通过，但有多项缺陷）

1. 订阅页添加本地 RSS `http://127.0.0.1:8765/feed.xml`（类型文章），点击刷新：toast「刷新完成：拉取 2 条，新增 2，更新 0」，列表出现两篇文章（`57_sub_article_loaded.png`）。
2. 点第一篇进入资源详情，点「阅读文章」：HTTP 日志出现 `GET /articles/1.html 200`，页面渲染出正文段落（含「图片之后的段落」），说明真实正文抽取链路已工作。
3. 实测缺陷：
   - 打开文章时设置 `sub_message("正在加载正文…")`，Ready 分支未清空，页面左上长期残留「正在加载正文…」；
   - 文章卡片仍显示「文章阅读占位」占位文案；
   - 资源详情/文章卡片副标题显示 `http://127.0.0.1:8765/feed.xml`。按 `XY-PLAN-016` 口径，副标题应展示来源名（如「星阅测试订阅源 · 时间」）而非文章链接；实际问题是添加订阅未填名称时 `subscription_sources.name` 以 feed URL 充作默认名，且 `FeedFetchPort` 丢弃了已解析的 feed title、刷新未回填（详见 `XY-PLAN-027 §3.5.3`）；
   - 订阅正文 HTML 的 `<img src="/img/test.png">` 被文本抽取剥离，无图片占位（CHAIN-05 的阅读页图片能力未套用到订阅文章）。
4. 代码定位：`apps/reader-desktop/src/bindings/subscription/subscription_reader.rs:161` 设置加载提示、Ready 分支未清空；`apps/reader-desktop/ui/pages/SubscriptionStagePage.slint:462` 仍写死「文章阅读占位」。
5. 结论：CHAIN-01 主链路可用，判 🟡（4 项缺陷待修）。

### 3.8 CHAIN-02 远程封面（P0 崩溃）

1. 准备 240×360 PNG 封面 `/tmp/xy8test/www/img/cover.png`。
2. 将《本地图片书》的 `books.cover_url` 设为 `http://127.0.0.1:8765/img/cover.png`。
3. 在阅读页点击左上返回箭头回书架：HTTP 日志出现 `GET /img/cover.png 200`，封面磁盘缓存生成 `/tmp/xy8test/data/cache/covers/268e1fa1…3817.img`（2886 B），随后应用崩溃退出，只剩浏览器窗口（`84_shelf_before_restart.png` 记录崩溃前书架状态；崩溃后无星阅窗口）。
4. 带正确 `XINGYUE_DATA_DIR` 重启立即崩溃，`run3.log`（证据 `cover_panic_run3.log`）：
   ```
   thread 'main' (5073) panicked at src/bindings/cover_surface.rs:145:23:
   RefCell already mutably borrowed
   ```
5. 代码定位：`apps/reader-desktop/src/bindings/cover_surface.rs` 的 `finish_cover_probe` 持有 `let mut borrowed = state.borrow_mut()` 未释放就 `return refresh_current_cover_surface(state, window);`，后者第 145 行 `state.borrow()` 二次借用触发 panic。
6. 规避与恢复验证：清空 DB `books.cover_url=NULL` 并删除 `cache/covers` 目录后重启正常（`87_restart_after_clear_cover.png`）。缺陷未修，仅记录。
7. 结论：CHAIN-02 ❌ P0 崩溃。

### 3.9 维护页专项（分类/滚动/缓存/诊断/备份/WebView2）

#### 3.9.1 常规 1280×950 窗口发现的两个交互缺陷

1. **「数据与存储」分类按钮点击无效**：点击左栏「数据与存储」多次，仅 hover 背景变化，右栏始终显示「设置与维护」；代码 `apps/reader-desktop/ui/pages/MaintenancePage.slint` 按钮发出 `clicked => { root.set-category(...) }`，但 `apps/reader-desktop/ui/app.slint` 的 MaintenancePage 绑定约 436–468 行只绑 `category <=> MaintenanceUi.maintenance-category`，**未接 `set-category(index) => MaintenanceUi.set-maintenance-category(index)`**（`42_data_storage.png`）。
2. **维护页 ScrollView 滚动失效**：1280×950 下右侧内容底部在「浏览器验证辅助」处被视口裁切；鼠标在内容区多个位置滚轮向下（button5）多轮均不动；点击内容后 Tab 遍历焦点可到屏幕外控件但视图不跟随滚动（`45_maintenance_scrolled.png`；Tab 后焦点在视口外）。导致缓存概览/清理、诊断、备份/恢复、功能入口在默认窗口不可达。
3. 处理：另开 `DISPLAY=:100`（1400×2400）将窗口放大到 1300×2200 后，整页卡片一屏可见（`93_tall_maintenance.png`），据此继续完成以下功能验证；缺陷本身未修。

#### 3.9.2 缓存概览与清理（高窗口下）

1. 高窗口维护页显示：缓存共 6 条、占用 17.9 KB，最近访问 2026-12-30 08:16；分类列表章节 4 条 12.1 KB、图片 2 条 5.8 KB，音频/视频/文章/其他 0 条。
2. 点击「章节」行右侧「清理」→ 弹出确认框「确认清理缓存？将清理该类型缓存文件与缓存记录，不影响书架、进度、书源、订阅与设置，操作不可恢复」→「确认清理」（`95_clear_chapter_click.png`）。
3. 结果：toast「已清理章节缓存：4 条，释放 12.1 KB；书架、进度、书源、订阅与设置均未受影响」；缓存概览变为 2 条 5.8 KB；`cache/chapters` 目录清空；DB `books=2, book_sources=31, subscription_sources=1, subscription_articles=2, app_settings=3` 保持不变（`96_after_clear_chapters.png`）。
4. 点击「清理全部缓存」→ 确认清理：toast「已清理全部缓存：2 条，释放 5.8 KB…」，概览变为 0 条 0 B，`cache/` 下无文件（`98_after_clear_all.png`）。
5. 结论：缓存统计/分类清理/全量清理与保护语义通过；入口在默认窗口不可达与分类切换失效属缺陷。

#### 3.9.3 诊断导出

点击「导出诊断」：toast「诊断报告已导出」，自动写入 `/tmp/xy8test/data/cache/diagnostics/xingyue-diagnostic-1798590022260.txt`（无需文件选择器）。报告含应用版本 0.1.0、schema 11、22 表数据量（书籍 2、章节 5、书源 31、订阅源 1、订阅条目 2）、平台能力矩阵、最近错误/网络失败为空、最近备份无（`diagnostic_report.txt`）。结论：通过。

#### 3.9.4 备份与恢复

1. 点击「导出备份」：toast/行内提示「本地备份已导出（仅用户权威数据，不含缓存与正文）」，生成 `/tmp/xy8test/data/backups/backup-1798590073010.json`（44,832 B）。JSON 含 `manifest`（format_version 1、schema_version 11、18 个数据集、exported_at）与 `payload`（18 个数据集）（`101_export_backup_click2.png`）。
2. 点击「从备份恢复」：卡片出现「最近备份 backup-1798590073010 · schema v11 · 18 个数据集」「将用最近备份覆盖当前数据，请再次点击确认恢复」红色警示及「确认恢复/取消」按钮（`102_restore_click.png`）。
3. 点击「确认恢复」：提示「已恢复备份 backup-1798590073010（18 个数据集）」（`103_restore_done.png`）；DB 检查书籍 2、书源 31、订阅源 1、订阅条目 2 正常。结论：通过。

#### 3.9.5 浏览器验证辅助（WebView2）

1. 点击「安装组件…」：提示「无法打开文件选择器，请稍后重试」（`104_webview_install.png`）——本 VM 无 portal，无法选择安装包，未完成安装验证。
2. 点击「卸载组件」：提示「组件已卸载：不会驻留任何浏览器进程」（`105_webview_uninstall.png`）。`browser_assist_enabled` 仍为 false。
3. 结论：仅验证 UI 反馈与未安装状态；WebView2 实际安装/启动/挑战回注在 Linux 无 portal 环境与 Windows 专属运行时上均未验证。

### 3.10 替换净化 fancy + 多行输入（提交 `31cf5b2` 修复复验）

1. 入口：维护页「功能入口→替换净化」进入规则页，点击「新建规则」。
2. 填写名称 `linux-fancy-multiline`；查找内容 `(?<=A)B(?!C)`；替换为在**多行 TextEdit** 中输入两行 `LINE1`、回车、`LINE2`；保持「正则：开、标题范围：关、正文范围：开、启用：开」，点击「保存规则」（`108_rule_filled2.png`）。
3. DB `replace_rules` 保存结果：
   - `pattern = (?<=A)B(?!C)`
   - `replacement` 的字节值为 `LINE1\nLINE2`（真实换行，非字面 `\n` 字符）
   - `is_regex=1, scope_content=1, is_enabled=1, timeout_ms=3000`。
4. 夹具章节加入 `REPLACE-AB-END and ABC-KEEP`；清空缓存后打开《本地图片书》第一章，阅读页显示：
   ```
   REPLACE-ALINE1
   LINE2-END and ABC-KEEP
   ```
   即 lookbehind/lookahead 生效（`AB` 被替换且换行保留，`ABC` 未被匹配），同时章节图片正常显示（`111_reader_after_replace.png`）。
5. 结论：通过（补充验证了 fancy 回溯与多行替换输入；原先 12,342 字符规则由 `XY-IMPL-077` 记录）。

## 4. 缺陷清单（初始实测确认；修复与复验结果见 §4.2 与 `XY-IMPL-078`/`XY-IMPL-079`）

| 编号 | 级别 | 来源 | 现象与复现 | 根因/定位 | 证据 | 状态 |
| --- | --- | --- | --- | --- | --- | --- |
| LINUX-001 | P0 崩溃 | CHAIN-02 | 书籍 `cover_url` 指向有效远程 PNG，返回书架触发下载缓存成功后应用 panic 退出；带缓存重启立即再崩。清空 `cover_url` 与 `covers` 缓存可恢复 | `apps/reader-desktop/src/bindings/cover_surface.rs::finish_cover_probe` 持有 `borrow_mut()` 期间调用 `refresh_current_cover_surface`，后者 `state.borrow()` 二次借用 → `RefCell already mutably borrowed`（145 行） | `cover_panic_run3.log`、`87_restart_after_clear_cover.png` | 已修复·已复验（`XY-IMPL-078`） |
| LINUX-002 | P1 功能失效 | WIN-005 | 带标准 Legado `exploreUrl`（分类文本/JS，而非 URL）的源无法进入真实发现分类，报「不支持的发现地址」 | `explore.rs::CompositeExploreSource::route` 要求 `explore_url` 为 `fixture://` 或 `http(s)://`；而 `pipeline/search.rs::explore_categories` 将 `exploreUrl` 按分类 JSON/`名称::url`/`@js:` 解析，两端口径冲突 | `15_win005_explore_categories.png` | 已修复·已复验（`XY-IMPL-078`） |
| LINUX-003 | P1 UI 失效 | XY-PLAN-025 Phase6 | 维护页左栏「数据与存储」点击无反应，右栏不切换 | `apps/reader-desktop/ui/app.slint` MaintenancePage 绑定漏接 `set-category(index) => MaintenanceUi.set-maintenance-category(index)`，`page_ui.slint:629` 的 `set-maintenance-category` 无回调接线 | `42_data_storage.png` | 已修复·已复验（`XY-IMPL-078`） |
| LINUX-004 | P1 UI 失效 | XY-PLAN-025 Phase6 | 1280×950 下维护页 ScrollView 滚轮/焦点遍历均不滚动，底部缓存/诊断/备份/功能入口被裁切不可达；放大窗口可绕过 | `MaintenancePage.slint` ScrollView 高度绑定 `root.scroll-height` 与内容总高/视口关系异常，导致 ScrollView 未形成可用滚动范围 | `45_maintenance_scrolled.png`、`93_tall_maintenance.png` | 已修复·已复验（`XY-IMPL-078`） |
| LINUX-005 | P2 文案/数据展示 | CHAIN-01 | 订阅文章正文加载完成后左上残留「正在加载正文…」；舞台眉题「文章阅读占位」；副标题显示 feed URL（来源名未回填，非卡片取错链接）；正文内嵌 `<img>` 被静默剥离 | `subscription_reader.rs:161` 设置 `sub_message` 后 Ready 分支未清空；`SubscriptionStagePage.slint:462` 硬编码占位标题；副标题按设计取 `source.name`，但 `AddSubscriptionSource` 空名回落 URL 且 `FeedFetchPort` 丢弃 feed title、刷新未回填；正文抽取仅文本 | `57_sub_article_loaded.png` | 005a/b/c 与 005d Phase 1/2 已修复·已复验（`XY-IMPL-078`、`XY-IMPL-079`） |


### 4.2 修复复验（`XY-IMPL-078`）

- `build-linux-009`（commit `181dd02`，run `52653595324`）：`LINUX-001` 远程封面首次加载/返回书架/带缓存重启均无 panic；`LINUX-002` 标准 `exploreUrl` 源显示「玄幻/都市」分类并可进书单，空值仍提示未配置；`LINUX-003` 宽屏切换「数据与存储」正常；`LINUX-005a/b/c/d（Phase 1）` 加载提示清除、眉题「文章阅读」、来源名回填「星阅测试订阅源」、正文出现 `[图片：测试图片]` 占位；`LINUX-004` 首轮修复滚轮仍不可用。
- `build-linux-010`（commit `8622b62`，run `52659285331`）：`LINUX-004` 1280×950 滚轮可到达底部「功能入口」，760 宽窄屏切换与滚动正常；`LINUX-003` 窄屏切换通过。
- `build-linux-011`（commit `fce5c6c`，run `52668752597`，格式修正 `96c6e67`）：`LINUX-005d Phase 2` 通过——第一篇正文按位置显示 PNG；滚轮可见 JPEG「图片格式不受支持（当前仅支持 PNG）」与 HTTP 404 占位；切换第二篇只显示其独立图片；关闭舞台期间慢图返回无旧图回填、进程存活；重开第一篇与重启应用均命中磁盘缓存（未再请求 `/img/test.png`）并正常渲染；`content_cache_entries` 登记 `kind='image'`。
- 截图证据：`docs/test/evidence/linux-gui-20261230/xy-impl-078/`、`docs/test/evidence/linux-gui-20261230/xy-impl-079/`；完整过程、命令与产物 SHA-256 见 `XY-IMPL-078`、`XY-IMPL-079`。

### 4.1 环境受限项（不判缺陷）

- 系统文件选择器不可用：书源导入「选择文件」与 WebView2「安装组件…」均因无 `xdg-desktop-portal`/D-Bus 报错（`121_crop.png`、`104_webview_install.png`）。需要在 Windows 真机或带桌面会话（已启动 portal 的 Linux 桌面）复核。
- Windows 专属：WIN-001 的 `windows_subsystem` 控制台隐藏仅能做源码静态确认（`main.rs:6`）；Windows WebView2 运行时安装/卸载/挑战回注无法在 Linux 验证。
- XY-PLAN-025 Phase 5 的内存/几何/位图预算与 TXT 流式性能无 GUI 可观测断言，本轮未做独立基准，只引用既有自动化测试结果。
- CHAIN-04 的代理设置与诊断已验证；zstd/socks/multipart/WebView 挑战等剩余网络兼容项未做本轮 GUI 复验。

## 5. 总结与建议

1. **可交付结论**：`build-linux-008`（`31cf5b2`）在 Linux Xvfb 下能启动并完成书架、阅读、发现、订阅、书源、缓存、字体、双页视图、替换净化等主路径；WIN-002/003/004/006/007（JSON/URL）/008/009/010、CHAIN-04、CHAIN-05、XY-PLAN-026、fancy+多行替换通过。
2. **阻断项**：先修 LINUX-001（远程封面返回书架 P0 panic，代码属面板并发借用错误），否则任何带远程封面的书籍每次返回书架都可能崩溃，且崩溃后缓存残留会导致重启循环崩溃。
3. **高优 UI/功能项**：修维护页分类按钮未接线与 ScrollView 滚动失效（否则默认窗用户无法到达缓存/备份/诊断区）；修 WIN-005 的 `exploreUrl` 路由口径；修 CHAIN-01 的加载提示清理、舞台眉题、来源名回填与内嵌图片。修复方案与验收口径统一见 `XY-PLAN-027` 与 `01_issue_register.md`。
4. **复验建议（已执行）**：`LINUX-001`～`004` 与 `LINUX-005a/b/c`、`LINUX-005d Phase 1` 已通过 `build-linux-009/010` GUI 复验（见 §4.2、`XY-IMPL-078`）；`LINUX-005d Phase 2` 已通过 `build-linux-011` GUI 复验（见 §4.2、`XY-IMPL-079`），`XY-PLAN-027` 范围内问题全部关闭。系统文件选择器、Windows 专属项与 WIN-001 仍需在带 portal 的 Linux 桌面或 Windows 真机补测；测试夹具 `/tmp/xy8test/www`（含 `cover.png`、RSS、图片文章与标准 `exploreUrl` 源）可继续复用。

## 6. 证据索引

- 截图与文本证据：`docs/test/evidence/linux-gui-20261230/`
  - 构建与常规界面：`01_shelf.png`、`03_account_menu.png`、`02_win006_search_enter.png`、`13_win004_discover_scrolled.png`、`15_win005_explore_categories.png`、`18_win003_back_to_shelf.png`
  - 书源：`07_win007_imported30.png`、`09_win009_search_tab.png`、`11_win009_saved.png`、`115_discover_crop.png`、`115_detail_crop.png`、`115_toc_crop.png`、`115_content_crop.png`、`120_unknown_imported.png`、`121_crop.png`
  - 阅读/字体/双页：`22_plan026_double.png`、`23_plan026_hidden_decor.png`、`62_font_downloading.png`、`63_plan026_narrow780.png`、`64_plan026_narrow_reader.png`、`65_plan026_widen_restore.png`
  - 缓存/离线：`26_cache_overlay.png`、`28_cache_page.png`、`93_tall_maintenance.png`、`95_clear_chapter_click.png`、`96_after_clear_chapters.png`、`98_after_clear_all.png`
  - 代理：`40_chain04_saved_ok.png`、`41_restore_system.png`
  - 订阅/图片/封面：`57_sub_article_loaded.png`、`83_reader_img_ch1.png`、`87_restart_after_clear_cover.png`、`cover_panic_run3.log`
  - 订阅 Phase 2 图片渲染（`xy-impl-079/`）：`001_subscription_list.png`、`002_article1_png_rendered.png`、`003_article1_placeholders.png`、`004_article2_switch_render.png`、`005_close_stage_during_slow_load.png`、`006_reopen_article1_no_stale.png`、`007_restart_disk_cache_render.png`
  - 维护页导出/恢复/WebView2：`101_export_backup_click2.png`、`102_restore_click.png`、`103_restore_done.png`、`104_webview_install.png`、`105_webview_uninstall.png`、`diagnostic_report.txt`
  - 替换净化：`108_rule_filled2.png`、`111_reader_after_replace.png`

## 5. 2026-12-30 补充：CI 修正与 XY-TEST-004 剩余项 Linux 实测

### 5.1 CI 修复结果

- `ci #76`（run `52669880674`，commit `96c6e67`）失败：独立桌面壳 `62 passed; 3 failed; 2 ignored`，为 3 个桌面单测期望值写错（`subscription_images` 2 项、`explore` 1 项），不是产品功能回归。
- 修正提交 `47dd15b test(desktop): 修正订阅图片块与发现路由单测` 已推送；`ci #77`（run `52674365684`，commit `47dd15b`）状态 success（耗时 10m 52s）。详见 `XY-IMPL-079 §6.1`。
- 按用户要求本轮不重新构建 Linux 版本，补测继续使用现有 `build-linux-011`（`fce5c6c`）产物。

### 5.2 XY-TEST-004 剩余项补测

环境：`build-linux-011` 二进制 `/tmp/xy11build/xingyue-reader-desktop`，隔离数据目录 `/tmp/xy13test/data`，Xvfb `:101` + openbox，软件渲染；证据目录 `docs/test/evidence/linux-gui-20261230/xy-test-004/`（24 张截图）。完整操作表见 `XY-IMPL-079 §6.2`，摘要：

| 类别 | 通过项 | 结果 |
|---|---|---|
| 主题（T-BG-01/06） | 米白/护眼/墨夜/豆沙四主题切换、护眼重启保留 | ✅ |
| 视图/排版（T-SET-01/02/03/06/09） | 单页↔双页重排与装饰按钮启用、滚动模式入口、双页重启保留 | ✅ |
| 双页（T-SPREAD-06/11） | 右页翻到下一跨页（第 3-4/4 页）、字号 17→19px 重排为 1/5 屏再还原 | ✅ |
| 目录/搜索/浮层（T-INT-06/07/10） | 3 章目录跳转第 1 章、搜索「5」跳转并提示、三点菜单与设置/主题/排版/翻页面板 | ✅ |
| 滚动/选区/查词 | 滚动 3 格到 23.0%（字符 301/1310）、长按选区出现复制｜查词、查词浮层显示「未配置启用的词典规则」引导 | ✅ |
| 书签（T-INT-05） | 分页模式第 3-4 页添加书签→切第 2 章→书签跳回成功 | ✅ |
| 书签（T-INT-05，滚动模式） | 滚动到 20.0%（偏移 262）添加书签→切章→书签跳回 | ❌ `LINUX-006`：摘录错误取成页首「第 1 段」，跳转提示「未找到书签摘录，已定位到章节开头」并回 0.0% |

### 5.3 新增缺陷 LINUX-006（已修复待构建复验）

- 级别/关联：P1，`XY-TEST-004 T-INT-05`。
- 根因：`apps/reader-desktop/src/bindings/bookmark.rs::on_toggle_bookmark` 书签偏移取 `reader.offset()`（滚动模式为章内任意偏移），摘录却取 `reader.snapshot().page_text`（分页页起点文本）；恢复锚点在偏移 ±200 字窗口匹配不到页首摘录，按契约退回章首。
- 修复提交：`1da89e6 fix(desktop): 滚动模式书签摘录从当前偏移起取`，改为从 `reader.content().text` 按 `reader.offset()` 起取 60 字，并补充 2 个桌面单测；本地 `cargo fmt --check`、`cargo check --tests --offline` 通过。
- 状态：**已修复·待下次 Linux 构建 GUI 复验**；现有 `build-linux-011` 不含该提交，不宣称 GUI 已通过。分页模式书签在同一构建上已验证通过。

### 5.4 仍未覆盖

- `XY-TEST-004` 的 Windows 真机项（T-WIN 工作区/DPI/多显示器/任务栏/PE/WebView2）、T-BG-02 像素取色、T-SET-04/05/07/08/11/12、T-SPREAD-01/02/04/05/07/09/10/12/13/14、T-INT-01～04/08/09、T-REG-01～10 本轮未逐项执行（T-SET-07/T-SPREAD-13 窄宽回退沿用 `XY-IMPL-075` 已通过记录）。
- `XY-TEST-005 §4.1` 环境受限项不变：Linux 无 portal 系统文件选择器、Windows WebView2/控制台隐藏等仍待对应平台复验。

## 6. 2026-12-30 第二轮补充：XY-TEST-004 双页视觉、选区与回归 Linux 实测

- 构建/环境不变：`build-linux-011`（`fce5c6c`）、隔离数据目录 `/tmp/xy13test/data`、Xvfb `:101` + openbox；按用户要求不重新构建 Linux 版本。本轮新增证据 `docs/test/evidence/linux-gui-20261230/xy-test-004/25_*.png`～`49_*.png`（25 张），逐项结果见 `XY-TEST-004 §13`、`XY-IMPL-079 §7`。
- 本轮补测通过：四主题精确取色与主题卡一致性（T-BG-02/03/04/05）；双页装饰开关独立/组合/无重排（T-SET-04/05）；重置阅读设置（T-SET-08）；双页页宽/页缝/配对/奇数末页单页/页码/单双切换锚点/右页缓存/快速占位升级/行距重排/主题切换（T-SPREAD-01/02/03/04/05/07/09/10/11/12）；左/右页选词查词、跨页拖选双向钳制、翻页选区清理、进度比例、上下章边界（T-INT-01/02/03/04/08/09）；50 次快速翻页/切章稳定性、RSS 采样、冷启动首帧 589ms、书架/发现/订阅回归、退出重启（T-REG-01～06/09/10）。
- **本轮无新增缺陷，无业务代码修改。**
- 仍未覆盖：`T-SPREAD-14`（示例书无图片/特殊字符）、`T-REG-07`（TXT 导入/离线缓存浮层未重跑）、`T-REG-08`（维护页数据与存储区未重进）、`T-SET-10/11/12`，以及全部 Windows 真机项、系统文件选择器与 WebView2 等平台专属项。
- `LINUX-006` 状态不变：修复 `1da89e6` 已入分支，但现有 `build-linux-011` 不含该提交，GUI 复验待下次 Linux 构建或 Windows 真机；不宣称 GUI 已通过。

## 7. 2026-12-30 第三轮补充：XY-TEST-004 剩余 Linux 可测项（排版 / 字体 / TXT / 存储 / 兼容 / 窄屏 / 图片缺字）

- 构建不变：`build-linux-011`（`fce5c6c`），Xvfb `:101` + openbox；主数据 `/tmp/xy13test/data`，旧设置夹具 `/tmp/xy15old/data`，本地图片源夹具 `http://127.0.0.1:8765`。本轮不重建 Linux 版本，仅使用现有构建补测并提交记录。
- 已补测通过（`XY-TEST-004 §14`）：`T-SPREAD-11` 剩余字距/段距/缩进；`T-SPREAD-12` 双页切换内置下载字体；`T-REG-07` 本地 TXT 导入与阅读页离线缓存浮层；`T-REG-08` 维护页数据与存储（配额 512↔576 MiB 持久化、占用明细、窄屏滚动）；`T-SET-10` 旧 `reader.settings` 兼容（默认单页/装饰关闭，保存后补齐 `view_mode`/`hide_page_seam`/`hide_page_border`）；`T-SET-12` 760×680 窄宽下排版页与维护页滚动/裁切；`T-SPREAD-14` 特殊字符与缺字双页（Emoji/组合字符/多语种/生僻字扩展区/超长 URL/长下划线，缺字占位方框不跨页不错位），以及本地图片源《本地图片书》章节 `<img>` 双页显示（`/chapters/1.html`、`/img/test.png` 均 200，480×270 PNG 居中位于段落间，右页续排后续段落，无裁切/跨页错位/panic）。
- `T-SET-11`（保存失败回退，可选）未做故障注入；外部字体导入受无系统文件选择器限制未测。
- 新增证据：`docs/test/evidence/linux-gui-20261230/xy-test-004/50_*.png`～`69_*.png`（20 张）。**本轮无新增缺陷、无业务代码修改。**
- `LINUX-006`（滚动模式书签摘录取当前偏移修复 `1da89e6`）仍待新 Linux 构建整体复测；现有 `build-linux-011` 不含该提交。

## 8. 2026-12-30 第四轮补充：build-linux-012 新构建整体复测与 LINUX-006 复验

- 构建：`linux-build #12`（tag `build-linux-012`，commit `0fedbf3a6390b8137b4c7a749bb545a8c77750cb`）状态 success（8m 59s）；`ci #79`（push `0fedbf3`）状态 success（10m 27s）。
- 产物核验：从 `linux-build-latest` 预发布资源下载，`VERSION.txt` 记录 commit `0fedbf3a6390b8137b4c7a749bb545a8c77750cb`、built_at_utc `2026-12-30T05:16:53Z`、BuildID `0212fb9b51630ee8e75a6d1bab25d220b4e6578c`；tar.gz SHA-256 `885864897b9b76b0b05f85d80d568f9badf9a80b7ebfb84398f2c3f4b3181dc3`，二进制 SHA-256 `379e2bcbaa2bccf1aa1024df38d3dc3e96c06150838f301ea4e93c5cee06c6d2`，与包内 `SHA256.txt` 一致；解压至 `/tmp/xy12build/xingyue-reader-desktop`。
- 环境：Xvfb `:101` + openbox；隔离数据目录 `/tmp/xy16test/data`（复制第三轮夹具，保留星阅示例书 / special / 本地图片书 / 本地图片源 / 双页与滚动设置），本地图片源 `http://127.0.0.1:8765`；新增证据 `docs/test/evidence/linux-gui-20261230/xy-test-004/70_*.png`～`78_*.png`（9 张）。

| 复测项 | 结果 | 证据 |
|---|---|---|
| 启动、书架与数据迁移 | ✅ 新构建启动进入书架，显示「全部 3 / 默认 3」及本地图片书、special、星阅示例书；退出后重启窗口约 537ms 出现（`xwininfo` 轮询），数据与设置保留 | `70_build012_cold_boot_shelf.png`、`78_build012_restart_resume_455.png` |
| T-SPREAD-14 内嵌图片回归 | ✅ 《本地图片书》双页第 1–2/2 页：480×270 PNG 居中显示于段落间，不裁切；右页从「图片之后的段落」续排，无跨页错位/panic | `71_build012_local_image_double.png` |
| T-SPREAD-14 缺字/特殊字符回归 | ✅ `special` 第一章双页第 1/2 屏：Emoji/组合字符/多语种/生僻字扩展区缺字以方框占位，左页末续到右页首无错位/裁切，无 panic | `72_build012_special_double.png` |
| 滚动模式进入与偏移显示 | ✅ 翻页模式切「上下滚动」；星阅示例书第三章显示「本章 34.7% · 字符 455 / 1310」，视口顶部为第 8 段，右侧滚动条正常 | `73_build012_scroll_offset455.png` |
| `LINUX-006` 书签摘录 | ✅ 偏移 455 添加书签，toast「已添加书签」；DB `bookmarks` 摘录为「第 8 段：星阅阅读切片用于验证书架打开…」（从当前偏移起取，非页首第 1 段）；书签列表显示「第 3 章 · 第三章 回到书架 · 当前位置」「偏移 455 · 第 8 段…」 | `74_build012_bookmark_added.png`、`75_build012_bookmark_list.png` |
| `LINUX-006` 书签跨章跳转与返回 | ✅ 点击旧书签（第一章偏移 742）跳到「本章 56.6% · 字符 742 / 1310」；再点当前书签（第三章偏移 455）返回「本章 34.7% · 字符 455 / 1310」、视口顶部第 8 段，无「未找到书签摘录」提示、未退回章首 | `76_build012_jump_ch1_742.png`、`77_build012_jump_back_455.png` |
| 退出重启恢复 | ✅ Alt+F4 退出后重启，直接恢复阅读并保持滚动模式与偏移 455/1310（34.7%，顶部第 8 段），窗口出现约 537ms | `78_build012_restart_resume_455.png` |

- **`LINUX-006` 已通过 `build-linux-012` GUI 复验并关闭**；本轮无新增缺陷、无业务代码修改。
- 仍未覆盖：`T-SET-11`（可选故障注入）、外部字体导入（Linux 环境无系统文件选择器）、全部 Windows 真机/平台专属项；Linux 补充实测不替代 Windows 真机验收。

## 9. 2026-12-30 第四轮补充：T-REG-11 网络书源导入（build-linux-012）

- 背景：核对 `XY-TEST-004` 清单发现原 `T-REG` 仅覆盖 TXT 导入/离线缓存，缺独立“网络书源导入”项；本轮在 `build-linux-012`（`0fedbf3`）上补充 `T-REG-11` 并实测通过，清单口径更新为 7 组 72 项。
- 环境：Xvfb `:101` + openbox；全新隔离数据目录 `/tmp/xy17test/data`；本地 HTTP 夹具 `http://127.0.0.1:8765`（Python `ThreadingHTTPServer`，日志 `/tmp/xy17test/http.log`）；新增证据 `docs/test/evidence/linux-gui-20261230/xy-test-004/79_*.png`～`87_*.png`（9 张）。

| 步骤 | 结果 | 证据 |
|---|---|---|
| 导入弹窗 | ✅ 书源管理→导入书源：文本区支持粘贴 JSON 或输入文件/网络地址，说明「支持粘贴 JSON、本地文件路径或 http(s) 地址；拖拽文件暂未支持。」 | `79_build012_net_source_dialog.png` |
| HTTP 源导入 | ✅ 输入 `http://127.0.0.1:8765/source_net.json`→HTTP `GET /source_net.json 200`；列表出现「网络验收书源 · 网络测试 · 文本」，toast「导入完成：新增 1，更新 0，失败 0」；DB `book_sources` 1 条且启用 | `80_build012_net_source_imported.png` |
| 源详情 | ✅ 显示源 URL、源名、分组「网络测试」、注释「T-REG-11 网络书源导入验收」及搜索/发现/详情/目录/正文规则页签 | `81_build012_net_source_detail.png` |
| 搜索与详情 | ✅ 发现搜索 `GET /s?q=...&page=1 200` 得 1 条《网络验收书》/链上作者；详情加载 `GET /book/1 200`、`GET /toc/1 200`，显示简介与「共 2 章 · 首章：第一章 网络抓取」 | `82_build012_net_source_search.png`、`83_build012_net_source_book_detail.png` |
| 加书架与正文 | ✅ 加入书架显示「已加入书架 · 已写入 2 章」；开始阅读 `GET /c/1 200`，第一章第 1/2 屏正常排版；第 2/2 屏 `GET /img/test.png 200`，480×270 PNG（`NET SOURCE TEST`）居中不裁切，图片下方段落完整 | `84_build012_net_source_added.png`、`85_build012_net_source_ch1_p1.png`、`86_build012_net_source_ch1_p2_image.png` |
| 下一章 | ✅ 底栏「下一章」切至「第二章 网络续读」（`GET /c/2 200`），正文正常显示，无空白章节/错误提示 | `87_build012_net_source_ch2.png` |

- **`T-REG-11` 通过；本轮无新增缺陷、无业务代码修改。**
- 仍未覆盖：`T-SET-11`（可选故障注入）、外部字体导入（环境无系统文件选择器）、全部 Windows 真机/平台专属项。

## 10. 2026-12-30 第四轮补充（二）：在线书源全链路（发现分类 / 搜索小说 / 换源）

- 背景：按用户列出的在线书源链路补齐清单缺口，新增 `T-REG-12` 发现分类书单全链路、`T-REG-13` 搜索小说全链路、`T-REG-14` 阅读换源；清单口径更新为 7 组 75 项，`T-REG-11~14` 共同覆盖网络书源导入、发现分类、搜索、阅读、目录/下一章与换源。
- 环境：`build-linux-012`（`0fedbf3`）；Xvfb `:102` + openbox；全新隔离数据目录 `/tmp/xy18test/data`；本地 HTTP 夹具 `http://127.0.0.1:8766`（日志 `/tmp/xy18test/http.log`）；通过 `http://127.0.0.1:8766/sources.json` 导入「网络发现源」（`/a`）与「备用发现源」（`/b`）2 个启用书源；新增证据 `xy-test-004/88_*.png`～`104_*.png`（17 张）。

| 链路 | 结果 | 证据 |
|---|---|---|
| 发现→书源→分类 | ✅ 发现页列出两源（分组「发现测试」）；点击「网络发现源」右侧出现「玄幻」「言情」分类 | `88_build012_discover_source_list.png`、`89_build012_discover_categories.png` |
| 分类→小说→详情 | ✅ 点「玄幻」`GET /a/explore/xuanhuan/1 200`，书单出现《网络验收书》《玄幻同源书》；点《网络验收书》`GET /a/book/1 200`、`GET /a/toc/1 200`，详情显示作者/来源/简介/共 2 章 | `90_build012_discover_category_books.png`、`91_build012_discover_book_detail.png` |
| 详情→加入书架→阅读 | ✅ 「已加入书架 · 已写入 2 章」；开始阅读 `GET /a/c/1 200`，第一章正文正常 | `92_build012_discover_added_shelf.png`、`93_build012_discover_reader_ch1.png` |
| 目录→跳转→下一章 | ✅ 目录抽屉显示「共 2 章 · 网络发现源」与两章列表；点第二章 `GET /a/c/2 200` 跳转成功；回第一章点「下一章」切到「第二章 网络续读」，无空白/报错 | `94_build012_toc_drawer.png`、`95_build012_toc_jump_ch2.png`、`96_build012_next_chapter_ch2.png` |
| 换源候选 | ✅ 阅读菜单→换源：候选「备用发现源 / 链上作者·网络验收书 / 分组：发现测试」；两源搜索与详情/目录校验均 200 | `97_build012_reader_menu.png`、`98_build012_switch_candidates.png` |
| 换源成功 | ✅ `GET /b/book/1`、`/b/toc/1`、`/b/c/2` 200；toast「已换源至『备用发现源』，共 2 章，进度已保留」；仍停在第 2 章并显示「换源后的新正文：来自备用发现源的第二章…」；DB `books` 同名书仅 1 条、来源/URL 已更新为 `/b`，`chapters` 两章 URL 为 `/b/c/*`，`read_progress` 保留 chapter_index=1 | `99_build012_switch_success.png` |
| 搜索→结果→详情→加入书架 | ✅ 发现搜索「搜索」：`/a/s?...200`、`/b/s?...200`，「找到 3 条结果」（两源《网络验收书》+《搜索验收书》）；点《搜索验收书》`/a/book/9`、`/a/toc/9` 200，详情显示搜索作者·网络发现源/共 2 章；加入书架显示「已加入书架 · 已写入 2 章」 | `100_build012_search_results.png`、`101_build012_search_book_detail.png`、`102_build012_search_added_shelf.png` |
| 搜索进入阅读→下一章 | ✅ 开始阅读 `/a/c/91 200` 显示「第一章 搜索起点」；下一章 `/a/c/92 200` 切到「第二章 搜索续读」正常 | `103_build012_search_reader_ch1.png`、`104_build012_search_next_chapter.png` |

- **`T-REG-12/13/14` 全部通过；本轮无新增缺陷、无业务代码修改。**
- 仍未覆盖：`T-SET-11`（可选故障注入）、外部字体导入（环境无系统文件选择器）、全部 Windows 真机/平台专属项。

## 11. 2026-12-30 第五轮补充：阅读设置与缓存成套复测与三缺陷修复复验

- 复测构建：`build-linux-012`（tag `build-linux-012`，commit `0fedbf3`）——Xvfb `:103` + openbox，全新隔离数据目录 `/tmp/xy19test/data`；按用户列出的项目完成阅读主题、排版（字号/字距/行距/段距/缩进/对齐/页边距）、字体下载、简繁、翻页模式/自动翻页、视图模式/双页装饰、重置、缓存设置与离线缓存全书/清理成套复测。
- 发现缺陷：`LINUX-007`（恢复默认后字体页双「使用中」、`fonts.json.active_font` 未回落）、`LINUX-008`（阅读设置→缓存→清理章节缓存按钮无响应）、`LINUX-009`（离线缓存清理成功后浮层章数/进度/缺失计数不刷新）。
- 修复提交：`862ec2f fix(desktop): 修复阅读设置字体状态与章节缓存清理反馈`、`0b25589 fix(desktop): 收敛字体目录残留 Active 状态展示`；完整根因/改动/单测见 `XY-IMPL-080`。
- 复验构建：`build-linux-013`（commit `862ec2f`）——Xvfb `:104` + openbox，隔离数据目录 `/tmp/xy19v13/data`（复制思源宋体已下载目录并预置 `fonts.json.active_font=builtin:source-han-serif-cn`，DB `font_family` 为 `system-default`）；新增证据 `docs/test/evidence/linux-gui-20261230/xy-test-004/105_*.png`～`138_*.png`（34 张）。

| 项目 | 结果 | 证据 |
|---|---|---|
| `LINUX-007` 字体状态收敛 | ✅ 残留 `active_font=思源宋体` + 设置 `system-default` 启动后 `fonts.json.active_font` 收敛为 `system-default`，字体页仅系统默认显示「使用中」，思源宋体显示「使用 / 已下载 · 点击使用」；界面选思源宋体再点恢复默认，DB 与 `fonts.json` 同步回 `system-default`，无双「使用中」 | `122_build012_font_after_reset_defect.png`、`131_build013_font_reconciled.png`、`132_build013_font_reset_fixed.png` |
| `LINUX-008` 设置缓存子页清理入口 | ✅ 点击「清理章节缓存」弹出统一确认框「确认清理缓存？」，确认后清理并 toast「已清空章节正文缓存」；不再无响应 | `124_build012_cache_clear_noop_defect.png`、`133_build013_cache_clear_confirm_fixed.png` |
| `LINUX-009` 离线缓存清理即时刷新 | ✅ 全书缓存 3/3 章 100% 后点清理→确认，浮层立即变为「已缓存 0/3 章 · 0%」「本次 3 章，其中 3 章还没有正文」，清理按钮禁用，toast；DB `content_cache_entries=0`，无需关闭重开 | `129_build012_cache_cleared_stale_defect.png`、`134_build013_cache_done.png`、`135_build013_cache_cleared_refreshed_fixed.png` |
| 阅读主题与配色 | ✅ 米白/护眼/墨夜/豆沙取色分别为 `#F5EFE3`/`#F2E8D5`/`#121417`/`#F0E2DC`，与 canonical 一致 | `106_build012_theme_page.png`～`109_build012_theme_bean.png` |
| 排版与字体/简繁/翻页/双页 | ✅ 字号 17→19px、字距 0→0.31em、行距 1.60→2.50、段距 0.50→2.80em、缩进 2 字/1 字/不缩进均生效并持久化；思源宋体 OTF 11,626,108 B + OFL 落盘并自动启用；繁体+转换即时生效；覆盖/左右滑动/上下滚动三模式及双页装饰生效；对齐/页边距/自动翻页为界面预览（既有口径） | `110_build012_layout_page.png`～`121_build012_hide_seam_border.png` |
| 缓存设置与离线缓存 | ✅ 配额 512→576 MiB、后续预取 3→4、前文预取 1→2、阈值 70→65%、仅 Wi-Fi 开→关，DB `cache.settings` 同步；仅 Wi-Fi 手动缓存按既有口径提示拒绝；关闭后全书缓存 3/3 100%，DB 3 条 | `123_build012_cache_settings.png`～`128_build012_cache_clear_confirm.png` |
| CI 与构建 | `ci #81`（`862ec2f`）失败：新增字体目录单测暴露 `status_fields` 残留 Active 分支仍投影「使用中」，由 `0b25589` 修复；`ci #82/#83`（`0b25589`）均 conclusion success（`ci #82` 分支 push 耗时 7m 52s，桌面单测全部通过；`ci #83` 为 tag 运行） | — |

- `LINUX-007/008/009` 修复经 `build-linux-013` GUI 复验通过；最终构建 `build-linux-014`（tag `build-linux-014`，commit `0b25589294cbcd4b9a02c48cbee8f57087ace9e4`，built_at `2026-12-30T07:20:20Z`）在 Xvfb `:104` + `/tmp/xy19v14/data` 回归：残留字体 active 启动即收敛、字体页无双重使用中（`136_build014_font_reconciled.png`）；设置缓存子页清理弹出确认框（`137_build014_cache_clear_confirm.png`）；离线缓存清理后即时刷新为 0/3 0%、3 章还没有正文且 DB 0 条（`138_build014_cache_cleared_refreshed.png`），与 `build-linux-013` 复验结论一致；产物 VERSION/SHA256 与下载包一致（tar SHA-256 `56b76c9f…3294`，二进制 SHA-256 `7dedf2f0…598b`）。
- 仍未覆盖：`T-SET-11`（可选故障注入）、外部字体导入（环境无系统文件选择器）、全部 Windows 真机/平台专属项；Linux 补充实测不替代 Windows 真机验收。

## 12. 2026-12-31 第六轮补充：`XY-PLAN-032 §4` 搜索按钮/状态行与手动暂停 GUI 实测

- **初测构建**：`build-linux-016`（commit `c433046`），Xvfb `:99` + openbox，隔离数据目录；本地慢速 HTTP 夹具（4s 延迟）+ SQLite 注入测试源、桌面示例源 fixture。初测发现并修复两项缺陷（详见 `XY-IMPL-096 §5`）：① 引擎会话适配未透传 `pause` 令牌，点击暂停后 UI 进入“暂停中…”但在途完成后自然结束并展示结果，未进入“已暂停”；② 启动书架分组恢复在只读连接池上执行兼容归一化 UPDATE，反复提示 `storage error: attempt to write a readonly database`。
- **复测构建**：`build-linux-017`（tag `build-linux-017`，commit `1350a561430e74a164e9412eefd7a71cea0f6e38`，`built_at_utc 2026-12-31T13:46:01Z`），二进制 SHA-256 `f0655a5a8f1799d7285ff57f38c21bfc33da2b76d2cf2638f304aca6c1fceda4` 与 `SHA256.txt` 一致；Xvfb `:99`，全新隔离数据目录（`XINGYUE_DATA_DIR`），慢速夹具 1s/4s 两轮。证据：`docs/test/evidence/linux-gui-20261231/xy-impl-096/01_*.png`～`12_*.png`。

| 项目 | 结果 | 证据 |
|---|---|---|
| 启动只读数据库报错 | ✅ 全新数据目录首次启动书架正常显示「全部 1 / 默认 1」与示例书，无红色恢复失败提示，应用日志无 `readonly database` | `01_build017_bookshelf_no_readonly_error.png` |
| 开始搜索主按钮/状态行 | ✅ 输入「测试」点 `▶ 开始搜索`：主按钮切换 `⏸ 暂停`，状态行显示「正在启动搜索…」并提供独立 `暂停`/`■ 停止`；请求 `GET /search?q=测试&s=1|s=2&page=1` | `02_running_button_pause.png` |
| 暂停初态（Draining） | ✅ 点击主按钮暂停后立即禁用为「暂停中…」，状态行「暂停中… 等待在途收尾：已扫描 0/2 · 在途 2 · 待搜索 0 · 已找到 0 条」，独立停止可用 | `03_draining_inflight2.png` |
| 在途收尾后进入已暂停 | ✅ 约 4s 后在途完成：主按钮 `▶ 继续`，状态行「已暂停：已扫描 2/2 · 在途 0 · 待搜索 0 · 成功 2 · 已找到 1 条」，已返回结果保留（同 `detail_key` 去重为 1 条） | `04_paused_after_inflight.png` |
| 已暂停 → 继续 → 完成 | ✅ 点击 `▶ 继续`（剩余 0）立即完成：主按钮 `▶ 重新搜索`，「找到 1 条结果」，无重复请求（夹具日志仍为 2 次） | `05_continue_completed.png` |
| 停止即时反馈与终态 | ✅ 重新搜索运行中点击独立 `■ 停止`，≤0.25s 投影「已停止：已扫描 0/2 · 保留 0 条结果」，主按钮为 `▶ 重新搜索`，无「继续」入口；请求被取消（夹具记录 BrokenPipe），未等待后台 4s 收尾 | `06_restart_running.png`、`07_stopped_fast_feedback.png`、`08_stopped_stable.png` |
| 多源暂停保留剩余队列 | ✅ 32 个同 host 测试源（并发档 12，host gate 5）：运行 0.7s 后暂停，进入已暂停「已扫描 12/32 · 在途 0 · 待搜索 20 · 成功 12 · 已找到 12 条」；暂停期间仅 12 次请求，剩余 20 源未派发；已返回 12 条结果保留 | `09_pause_32_sources_draining.png`、`10_paused_32_pending20.png` |
| 暂停 → 继续剩余源 → 完成 | ✅ 点击 `▶ 继续` 后状态「正在搜索…」（按本轮剩余显示 `已扫描 0/20 · 待搜索 20`），随后仅补发剩余 20 个请求（夹具总请求 32），完成「找到 32 条结果」 | `11_continue_remaining20_running.png`、`12_completed_32_results.png` |
| 连点防护 | 代码口径：App `begin_continue` 仅在 `Paused` 且 `resume` 存在时返回任务并立即切 `Running`，重复调用返回 `None`；引擎测试 `manual_pause_drains_inflight_then_pauses_with_remaining_sources` 覆盖暂停状态与剩余计数。GUI 未对双击时序做自动化压测。 | 单测 |
| 观察项（不阻断本轮，未改） | ① 停止后搜索历史区垂直留白较大（`08_stopped_stable.png`），属既有空态布局观感；② 「已暂停后继续」的进度按本轮剩余重算（`0/20` 而非累计 `12/32`），最终结果数正确但轮次口径未在文案标注，需后续确认是否需要累计显示。 | `08_*`、`11_*` |

- **复测结论**：`build-linux-017` 上 `§4` 核心交互（开始/暂停/暂停中…/继续/停止/重新搜索）、暂停保留剩余队列与继续补跑、停止 ≤1s 反馈且不可继续、只读数据库报错消失均符合 `XY-PLAN-032 §4`；`build-win-005`（同一 commit `1350a56`）已更新供 Windows 真机复测。
- **CI 与构建**：`build-linux-017`/`build-win-005` 构建均成功；分支提交 `1350a56` 的 CI 因新增引擎测试致 `search_session_phase1.rs` 433 行触发 G5 门禁失败，测试拆至 `manual_pause.rs` 后 `6125db7` CI（run 52977541674）success。
- **未验项**：Windows 真机点击验收、真实外网 711 源与超时软截止、换源两轮/deferred 状态标注与候选补齐状态、书源校验分步条、失败项重试/筛选（未纳入首版）未在本轮 GUI 实测；Linux 实测不替代 Windows 真机验收。

## 13. 2026-12-31 第七轮补充：源仓库前 3000 条书源规则支持度测试

- **来源与下载**：`http://www.yckceo.vip` 首页发布页给出的镜像 `https://www.yck2027.vip`，路径「阅读 → 书源」，列表共 6110 条（每页 100 条，62 页）。抓取前 30 页（第 1～3000 条）的源 ID，经站点 `GET /yuedu/shuyuan/jsons?id=id1-id2-...`（每批 50 条）下载并合并为本地数据集 `yckceo-test/yckceo-first-3000.json`（3000 条，约 32.3 MB；真实书源按仓库卫生要求不提交入库）。类型分布：文本 2740、图片 180、其他 29、视频 27、音频 24。
- **静态规则编译**：用当前 `xy-reader-rule::compile_source` 对 3000 条全部字段编译（`docs/test/evidence/yckceo-3000-20261231/static_support_summary.txt`）：
  - **无任何诊断 2119 条（70.6%）**；仅有不支持字段告警 143 条（4.8%）；**至少一个字段 Error 738 条（24.6%）**（单字段错误只丢该字段，不阻塞整源）。
  - 主要 Error 类别（按涉及源数，可重叠）：`unsupported_url_option` 172（全部为 `webView:true`）；`css_invalid` 367；`url_options_invalid` 101（单引号/JS 对象字面量等非严格 JSON）；`xpath_unsupported` 62；`connector_disallows_js_regex` 46；`connector_mixed_rule` 22；`regex_unsupported` 13（`\h/\H/\V` 与占有量词）；`js_directive_unsupported` 12；`regex_invalid` 8；`jsonpath_invalid` 4；`unclosed_quote` 4；`unbalanced_bracket` 3；`unclosed_template` 3；`xpath_invalid` 2；`unclosed_js_tag` 1。
  - CSS 细分主因（按涉及源数）：数字/负数/范围/排除索引 `[0]`、`[-1]`、`[!0]`、`[a:b]`、`p.0` 等 152；其他语法 113；JS 片段/前缀被当 CSS（`+@js:`、`@webjs:` 等）83；常量 URL/字面量分支 69；XPath 语法混入 CSS（`/a/@href`、`[@attr]` 等）59；模板/JSONPath 混入 56；无 `@css:` 的 `class.`/`tag.`/`id.` 默认语法 39；`+/-/,` 特殊前缀 39；Jsoup 扩展伪类 17；`css:` 无 `@` 前缀 3；`@JSon:`/`@XPath:` 大小写前缀 16。
  - XPath 缺口（按源数）：`text()` 节点 16、`contains()` 谓词 16、`text()=` 谓词 9、`@属性`节点结尾 5、`and` 复合谓词 3、`starts-with()` 2、`position()` 1、`not()` 1 等。
  - 告警字段（188 处）：`ruleBookInfo.canReName` 160、`ruleContent.sourceRegex` 15、`ruleContent.webJs` 13。
- **运行时 GUI 实测**：将 3000 条按 `bookSourceUrl` 去重后 2569 条（重复 URL 431 条）灌入隔离数据库，在 `build-linux-017`（commit `1350a56`，尚未包含 `db49436` 的 challenge 截断修复）上 Xvfb `:99` 启动并搜索「斗罗大陆」：
  - 启动正常，书架加载 2569 条书源配置无报错（文本 2342 条参与文本搜索，另有音频 23/图片 159/视频 24/其他 21 不参与）。
  - 搜索 10s：`已扫描 40/2342 · 在途 24 · 待搜索 2278 · 成功 1 · 失败 39 · 已找到 33 条`（首个成功源返回 33 条）。
  - 搜索约 60s：`已扫描 305/2342 · 在途 23 · 待搜索 2013 · 成功 32 · 失败 273 · 取消 1 · 已找到 814 条`；大量失败来自失效站点/反爬/登录/JS 宿主 API/WebView 等运行期因素，未逐源归因。
  - 运行约 60s 时仍触发一次已知 `challenge.rs:67` UTF-8 截断 panic（旧构建未修复，已在 `db49436` 修复并补单测）；本轮未用新构建复测该 panic 消失及完整 60s 软截止行为。
- **证据**：`docs/test/evidence/yckceo-3000-20261231/01_yck3000_home.png`、`02_yck3000_s10.png`、`03_yck3000_s60.png`、`static_support_summary.txt`。
- **结论与边界**：静态规则支持度约 75.4%（2119 无诊断 + 143 仅告警）；剩余约四分之一有字段级解析失败，优先缺口为 `webView:true`、Legado 索引语法、URL options 严格 JSON、CSS/JS/XPath 混写与连接器限制。运行期支持度受站点状态与 JS/WebView 能力影响显著，不能仅凭静态编译通过认定可用；本轮不替代 Windows 真机验收。

## 14. 2026-12-31 第八轮补充：`XY-PLAN-033 Part A` 规则的 3000 源静态复扫

- **背景**：按 `XY-PLAN-033 Part A` 落地 A1～A5 后复扫同一数据集 `yckceo-first-3000.json`，验证规则编译缺口收敛；本轮为静态编译复扫，不含 GUI/运行期实测。
- **结果**：至少一个字段 Error 的源数 **738 → 546**；统计文件 `docs/test/evidence/yckceo-3000-20261231/static_support_plan033_partA.txt`；字段级错误次数：`css_invalid 315`、`url_options_invalid 17`、`unsupported_url_option 197`（仍为 `webView:true`，待 Part B）、`xpath_unsupported 70`（多为 S-4 冻结边界）、`connector_disallows_js_regex 54`、`connector_mixed_rule 38`、`js_directive_unsupported 21`、`regex_unsupported 19`、`regex_invalid 12`、`jsonpath_invalid 5`、`unclosed_template 5`、`unbalanced_bracket 4`、`unclosed_quote 4`、`xpath_invalid 2`、`unclosed_js_tag 1`。
- **口径**：本轮仅统计字段级 Error 源数与错误次数，未重算 clean/warn_only 分类；与旧基线按“涉及源数”的统计不同构，不直接相减，也不据此宣称“无诊断+仅告警”比例精确提升。详细改动与单测见 `XY-IMPL-097`；`XY-SPEC-005` 已升至 v0.2（校订 2）。
- **未验**：真实外网运行期表现、Windows 真机与 Part B WebView 能力未在本轮验证；Linux 实测不替代 Windows 真机验收。

## 15. 2027-01-01：`XY-PLAN-033 Part B` / `XY-ADR-0021` WebView 页面执行（W1 核心）静态/协议验证

- **范围**：Part B 文档闸门完成，W1 核心落地（`XY-IMPL-098`）：`WebPageFetcher` 端口、`browser-assist` 协议 v2（`html`/`mode`/`script`/`script_result`）、Windows 宿主 HTML 载入与页面脚本、源引擎 `webView:true`/`webJs` 取回与错误映射、JS `java.webView*`/`startBrowser*`、桌面端口注入与设置卡片文案。
- **本地验证（Linux）**：`xy-reader-rule`、`xy-reader-js`（含 `web_page_host` 2 项）、`xy-reader-source`（`web_page_plan033` 4 项）、`xy-reader-platform`（mock sidecar 5 项）与 `apps/browser-assist` 协议 8 项测试通过；`engine_gate` 0/0、`ui_gate` app.slint=757 行 0/0。
- **3000 源复扫**：至少一个字段 Error 源数 546 → 442，`unsupported_url_option` 清零；归档 `docs/test/evidence/yckceo-3000-20261231/static_support_plan033_partB.txt`；`webJs` 为页面脚本原文不参与规则静态校验，口径与旧基线不完全同构。
- **未验**：Windows 真机（真实 WebView2 页面/`webJs`/`java.webView*`/组件开关/取消回收）与 GitHub Windows 构建未验；本轮为 Linux 协议/单测与静态扫描，不替代 Windows 真机验收。

## 16. 2027-01-01：`build-linux-018`（`26f48a3`）XY-PLAN-033 Part B WebView W1 核心 Linux GUI 实测

- **构建与产物**：GitHub Actions `linux-build.yml` run #18 成功（7m37s）；`build-linux-018`（tag 指向 `26f48a3`，`VERSION.txt` built_at `2026-12-31T16:36:31Z`）。下载包 `xingyue-reader-desktop-linux-x86_64.tar.gz` SHA-256 `8a6f6bfe…ffb2`、解压二进制 SHA-256 `710593be…e647c`，与 `SHA256.txt` 核对一致。CI（`ci.yml` #117，run `52999376914`，commit `26f48a3`）结论 **success**。
- **测试环境**：Xvfb `:99` + openbox，`XINGYUE_DATA_DIR=/tmp/xy20data` 隔离数据目录（禁用原有全部书源，仅启用 2 条本地测试源）；本地 HTTP 夹具 `127.0.0.1:8767`（`/s` 返回 1 条书，其他路径返回提示串），测试关键词 `test`。
- **证据目录**：`docs/test/evidence/linux-gui-20270101/plan033-partB/`（截图 `01_*`～`05_*`、`VERSION.txt`、`SHA256.txt`、`http_fixture_requests.log`、`README.md`）。

| 项目 | 结果 | 证据 |
|---|---|---|
| 启动与隔离数据 | ✅ 书架正常显示「星阅示例书 / 3章·本地示例」，日志无启动错误（仅 `Error watching for xdg desktop settings... no bus` 无害警告） | `01_build018_start_bookshelf.png` |
| 普通源搜索 | ✅ 搜索 `test`：`local-normal` 源经 HTTP 返回结果，列表显示「本地搜索成功 / 测试作者 / 本地正常源 · text」，页面显示「找到 1 条结果」 | `02_build018_search_empty.png`、`03_build018_search_webview_explicit_fail.png` |
| `webView:true` 源 Linux 显式失败 | ⚠️ 按 `XY-ADR-0021`（WebView 仅 Windows）未注入页端口的 Linux 构建显式失败而非静默回退：页面提示「部分源失败：本地WebView源: 暂不支持该类型」；HTTP 夹具日志仅有 `/s?q=test`、无 `/w` 请求，应用无崩溃/卡死 | `03_build018_search_webview_explicit_fail.png`、`http_fixture_requests.log` |
| 设置页“浏览器页面辅助（WebView2）”卡片 | ✅ 设置与维护页展示新标题，说明「仅 Windows 可选组件，默认关闭。开启后用于书源规则页面执行与站点浏览器验证，按需临时启动，完成或超时后立即关闭；平时不运行。」；Linux 状态为「组件未安装 / 已关闭」 | `04_build018_settings_webview_card.png` |
| 观察项（不阻断，未改代码） | ① Linux 上「安装组件…」按钮仍可点击，点击后红色提示「无法打开文件选择器，请稍后重试」（无系统文件选择器的文件选择器错误），未给出“仅 Windows 支持”的平台级提示；② 失败源在搜索结果的摘要文案为通用「暂不支持该类型」，未带 `webview_unavailable` 细节（引擎侧细节见日志/单测，UI 仅映射失败类别）。建议后续在平台禁用/说明安装按钮并考虑透出具体原因。 | `05_build018_settings_install_filepicker_error.png` |
| `webJs`/`java.webView*`/页面脚本/取消回收 | 未在本轮 Linux GUI 覆盖（依赖真实 WebView2 页面执行，仅 Windows 可用）；由本地 `web_page_host`/`web_page_plan033` 单测与平台 mock sidecar 测试覆盖 | 见 `XY-IMPL-098` |

- **结论**：`build-linux-018` 上 Part B W1 核心的 Linux 可验部分符合预期：普通源搜索可用；`webView:true` 源在无 WebView 能力的 Linux 上显式失败且不静默回退 HTTP（符合 `XY-ADR-0021`“仅 Windows”边界）；设置页卡片文案与 Linux 状态展示正确。
- **未验（不得写成达标）**：Windows 真机（真实 WebView2 页面执行、`webJs`、`java.webView*`、`startBrowser*`、组件安装/开启/关闭、取消回收、超时 `timeout_stage=webview`）以及 GitHub Windows 构建；Linux 实测不替代 Windows 真机验收。
