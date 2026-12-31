# Linux 桌面 GUI 实测问题登记（2026-12-30）

| 项目 | 内容 |
|---|---|
| 测试构建 | `linux-build-008` / run `52601712775` / commit `31cf5b2b21c6f55470b34982c4b65ef1f82303e9` |
| 测试记录 | [`XY-TEST-005`](../../../test/XY-TEST-005_GitHub_Linux构建桌面GUI实测记录_v1.0.md) |
| 修复方案 | [`XY-PLAN-027`](../../../plan/XY-PLAN-027_Linux桌面GUI实测问题修复方案_v1.0.md) |
| 证据目录 | `docs/test/evidence/linux-gui-20261230/` |
| 状态 | 已实施并通过 Linux GUI 复验（`LINUX-001`～`005d`；详见 `XY-IMPL-078`、`XY-IMPL-079`）；`LINUX-006` 已修复并于 `build-linux-012` GUI 复验通过（`1da89e6` / `0fedbf3`）；`LINUX-007/008/009` 已修复并通过 Linux GUI 复验（`862ec2f`、`0b25589` / `XY-IMPL-080`）；`LINUX-010/011/012`（UI 卡顿渲染/重绘专项）已修复并通过 `build-linux-015` Linux GUI 复验（`510eafc` / `XY-IMPL-089`） |

## 问题清单

| 编号 | 级别 | 关联 | 现象 | 根因定位 | 方案条目 | 状态 |
|---|---|---|---|---|---|---|
| LINUX-001 | P0 | CHAIN-02 | 远程封面缓存成功后返回书架 panic；带缓存重启重复崩溃，清空 `cover_url`/缓存可恢复 | `cover_surface.rs::finish_cover_probe` 在 `borrow_mut()` 守卫仍存活时调用 `refresh_current_cover_surface`，后者 `state.borrow()` 触发二次借用 | `XY-PLAN-027 §3.1` | 已修复·已复验（`181dd02` / `XY-IMPL-078`） |
| LINUX-002 | P1 | WIN-005 | 标准 Legado `exploreUrl`（分类文本/JSON/JS）报「不支持的发现地址」，真实发现分类不可用 | `CompositeExploreSource::route` 只放行 `fixture://`/`http(s)://`，与 `pipeline/search.rs::explore_categories` 的分类规则口径冲突 | `XY-PLAN-027 §3.2` | 已修复·已复验（`181dd02` / `XY-IMPL-078`） |
| LINUX-003 | P1 | XY-PLAN-025 Phase 6 | 维护页左栏「数据与存储」点击无反应，右栏不切换 | `ui/app.slint` 的 `MaintenancePage` 绑定漏接 `set-category(index) => MaintenanceUi.set-maintenance-category(index)` | `XY-PLAN-027 §3.3` | 已修复·已复验（`181dd02` / `XY-IMPL-078`） |
| LINUX-004 | P1 | XY-PLAN-025 Phase 6 | 1280×950 下维护页滚轮/焦点遍历均不能滚动，底部缓存/诊断/备份/功能入口不可达 | `MaintenancePage.slint` 用固定 `root.scroll-height` 包住 ScrollView 与侧栏，未按既有页面自然伸展模式布局，滚动范围失效 | `XY-PLAN-027 §3.4` | 已修复·已复验（`8622b62` / `XY-IMPL-078`） |
| LINUX-005a | P2 | CHAIN-01 | 订阅文章正文加载完成后仍残留「正在加载正文…」 | `subscription_reader.rs` `begin_open_subscription_article` 设置 `sub_message`，`ArticleReady`/`MediaReady` 分支未清空 | `XY-PLAN-027 §3.5.1` | 已修复·已复验（`181dd02` / `XY-IMPL-078`） |
| LINUX-005b | P2 | CHAIN-01 / XY-PLAN-016 | 文章舞台眉题硬编码「文章阅读占位」 | `SubscriptionStagePage.slint:462` 写死占位文案 | `XY-PLAN-027 §3.5.2` | 已修复·已复验（`181dd02` / `XY-IMPL-078`） |
| LINUX-005c | P2 | CHAIN-01 / XY-PLAN-016 | 订阅卡片/详情副标题显示 feed URL（如 `http://127.0.0.1:8765/feed.xml`） | 卡片元信息按设计展示「来源名 · 时间/分类」，但添加订阅未填名称时 `AddSubscriptionSource` 以 URL 充作 `name`，且 `FeedFetchPort` 丢弃 `parse_feed` 已解析的 feed `title`，刷新不回填 | `XY-PLAN-027 §3.5.3` | 已修复·已复验（`181dd02` / `XY-IMPL-078`） |
| LINUX-005d | P2 | CHAIN-01 / CHAIN-05 | 订阅正文内嵌 `<img>` 被纯文本抽取静默剥离，无图片或占位 | `ArticleContentPort`/`extract_article_text` 只返回纯文本，订阅舞台无富内容块与图片资源渲染 | `XY-PLAN-027 §3.5.4` | Phase 1 已实施·已复验（`181dd02` / `XY-IMPL-078`）；Phase 2 已实施·已复验（`fce5c6c`、`96c6e67` / `XY-IMPL-079` / `build-linux-011`） |
| LINUX-006 | P1 | XY-TEST-004 T-INT-05 | 滚动模式滚到章中（如偏移 262）添加书签，书签摘录错误记录为页首「第 1 段」；切章后从书签跳转提示「未找到书签摘录，已定位到章节开头」并回到 0.0% | `apps/reader-desktop/src/bindings/bookmark.rs::on_toggle_bookmark` 偏移取 `reader.offset()`（章内字符偏移），摘录却取 `reader.snapshot().page_text`（分页页首文本）；恢复锚点在偏移 ±200 字窗口匹配失败后按契约退回章首 | 补充修复 `1da89e6`（`XY-IMPL-079 §6.3`） | 已修复·已复验（`1da89e6` / `build-linux-012` `0fedbf3` / `XY-TEST-005 §8`） |
| LINUX-007 | P1 | XY-TEST-004 T-SET-08 / T-SPREAD-12 | 选择已下载思源宋体后恢复默认设置，DB `reader.settings.font_family=system-default`，但字体页「系统默认」与「思源宋体」同时显示「使用中」，且 `fonts.json.active_font` 仍为思源宋体 | 设置 `font_family` 为唯一事实源，但恢复默认未收敛字体注册表 `active_font`；`font_catalog.rs::status_fields` 又把注册表 `FontStatus::Active` 及残留 Active 分支投影为「使用中」 | `XY-IMPL-080 §2.1`（`862ec2f`、`0b25589`） | 已修复·已复验（`build-linux-013` / `build-linux-014` / `XY-IMPL-080`） |
| LINUX-008 | P1 | XY-PLAN-025 手动清理 | 阅读设置→缓存→「清理章节缓存」按钮点击无响应，无确认框/无 toast | `ReaderSettingsSheet.slint` 声明并触发 `clear-chapter-cache`，但 `ReaderPage.slint` 的实例化漏接该回调转发（底部 `ReaderCacheSheet` 已有转发） | `XY-IMPL-080 §2.2`（`862ec2f`） | 已修复·已复验（`build-linux-013` / `build-linux-014` / `XY-IMPL-080`） |
| LINUX-009 | P1 | XY-TEST-004 T-REG-07 / XY-PLAN-025 | 离线缓存浮层全书缓存 3/3 后清理确认，toast 与非数据库条目归零，但浮层仍显示「已缓存 3/3 章·100%」「0 章还没有正文」，关闭重开才变 0/3 | `maintenance_tasks.rs::finish_clear_cache_feedback` 成功分支调用 `project_reader_cache_from_snapshot` 刷新配额/按钮，但未调用 `reader_cache_task_projection::refresh_reader_cache_task_surface` 刷新 `cached_chapters`/`progress_ratio`/`missing_count` | `XY-IMPL-080 §2.3`（`862ec2f`） | 已修复·已复验（`build-linux-013` / `build-linux-014` / `XY-IMPL-080`） |
| LINUX-010 | P1 | 阅读设置→排版子页 / UI 操作卡顿 | 拖动字间距/行间距/段落间距滑块时每移动一个像素即整章重排、SQLite 写库与页图/滚动重建；旧构建拖动约 26 个 pointer move 累计 CPU 187 ticks≈1.87s | `ReaderLayoutSettings.slint::LayoutSliderRow` 的 `TouchArea.moved` 按住期间持续调用 `changed(step)`；Binder `on_set_letter_spacing/on_set_line_height/on_set_paragraph_spacing` 每次走 `run_settings_action` 保存并 `commit_settings→sync_reader_settings→apply_settings→reflow_loaded` 整章重排 | `XY-IMPL-089 §2.1` | 已修复·已复验（`build-linux-015` / `XY-IMPL-089`） |
| LINUX-011 | P1 | 阅读页上下滚动模式 / 渲染器与重绘 | 滚轮/触控板/拖动正文事件逐次同步合成整视口、整帧拷贝上传并重建字符几何；拖动滚动条每个 pointer move 写 SQLite；旧构建 20 次滚轮事件 CPU 61 ticks≈0.61s / 约 16 帧 | `ReaderText.slint` 事件直接 `scroll-by`；`reader.rs::scroll_reader_by/scroll_reader_to_y` 每事件立刻 `render_scroll_from_state→render_scroll_viewport→apply_rendered_frame`；`scroll_reader_to_ratio` 固定 `save_now=true` | `XY-IMPL-089 §2.2` | 已修复·已复验（`build-linux-015` / `XY-IMPL-089`） |
| LINUX-012 | P2 | 阅读页逐字字符项 / 发现页菜单焦点 | 选区未激活时也为整页/视口每字符实例化 Slint 矩形项并每帧新建字符模型、深拷贝整页几何；发现书源/分类菜单打开期间 30ms 常驻重复聚焦 | `ReaderText.slint` 无条件 `for cell in root.cells : Rectangle`；`reader_spread.rs::slint_frame_for` 每帧 `to_slint_cells()` + 新建 `VecModel`；`render_scroll_from_state`/`rebuild_reader_page` 克隆 `page.geometry`；`DiscoverPage.slint`/`DiscoverPanels.slint` 30ms `running: true/root.category-menu-open` Timer 反复 `focus()` | `XY-IMPL-089 §2.3` | 已修复·已复验（`build-linux-015` / `XY-IMPL-089`） |

## 口径修正说明

- `XY-TEST-005 §3.7/§4` 原写「副标题显示 feed URL 而非文章链接」不准确：按 `XY-PLAN-016`，资源卡片/详情副标题应展示来源名（如「星阅测试订阅源 · 时间/分类」），不是文章 URL。DB 中 `subscription_articles.link` 已正确保存文章链接；问题在于来源名被保存成了 feed URL，且刷新未用 feed title 回填。该口径已在 `XY-TEST-005` 与 `XY-PLAN-027` 中修正。
- 环境受限项（无 `zenity`/`xdg-desktop-portal`、Windows 专属 WebView2、Phase 5 内存/性能未独立复验）不列为产品缺陷，仍按 `XY-TEST-005 §4.1` 管理。

## 实施与复验记录

- 实施记录：[`XY-IMPL-078`](../../../engineering/XY-IMPL-078_Linux桌面GUI实测问题修复与复验记录_v1.0.md)。
- `build-linux-009`（commit `181dd02`）复验：`LINUX-001`、`LINUX-002`、`LINUX-003`、`LINUX-005a/b/c/d（Phase 1）`通过；`LINUX-004` 首轮修复滚轮仍不可用，退回追加修复。
- `build-linux-010`（commit `8622b62`）复验：`LINUX-004` 在 1280×950 滚轮可达底部「功能入口」，760 宽窄屏切换与滚动正常；`LINUX-003` 宽/窄屏切换通过。
- 证据截图归档：`docs/test/evidence/linux-gui-20261230/xy-impl-078/`、`docs/test/evidence/linux-gui-20261230/xy-impl-079/`。
- 实施记录：[`XY-IMPL-079`](../../../engineering/XY-IMPL-079_Linux订阅正文图片渲染与缓存复验记录_v1.0.md)。
- `build-linux-011`（commit `fce5c6c`，run `52668752597`）复验：`LINUX-005d Phase 2` PNG 按正文位置渲染、JPEG/404 中文占位、切换文章图片隔离、关闭舞台期间慢图无回填、重开/重启命中图片磁盘缓存且不回源。`XY-PLAN-027` 范围内问题全部关闭。

## 补充实测与修复（2026-12-30 12:12）

- `XY-TEST-005 §5`：使用现有 `build-linux-011` 对 `XY-TEST-004` 剩余 Linux 可测项补充实测（四主题、双页/滚动模式、字号重排、目录/搜索/书签、选区/查词、重启持久化），证据见 `docs/test/evidence/linux-gui-20261230/xy-test-004/`；除滚动模式书签外均通过。
- 新增 `LINUX-006`：滚动模式书签摘录取页首而非当前偏移，导致书签跳转退回章首。修复提交 `1da89e6` 按 `reader.content().text` 从 `reader.offset()` 起取 60 字，并新增 2 个桌面单测；本轮按用户要求不重新构建 Linux 版本，待下次构建或 Windows 真机做 GUI 复验。

## 第二轮 Linux 补测（2026-12-30 12:35）

- `XY-TEST-004 §13`、`XY-TEST-005 §6`、`XY-IMPL-079 §7`：使用现有 `build-linux-011` 补测双页视觉/主题取色/装饰开关/重置/单双锚点/末页单页/左右页查词/跨页拖选/选区清理/进度边界/快速翻页与回归；**本轮无新增缺陷，无业务代码修改**。
- 新证据：`docs/test/evidence/linux-gui-20261230/xy-test-004/25_*.png`～`49_*.png`（25 张）。
- `LINUX-006` 状态不变：已修复（`1da89e6`）·待下次 Linux 构建或 Windows 真机 GUI 复验。
- 仍未覆盖：`T-SPREAD-14`（示例书无图片/特殊字符）、`T-REG-07/08`、`T-SET-10/11/12`、全部 Windows 真机/PE/WebView2/系统文件选择器项。

## 第三轮 Linux 补测（2026-12-30 13:05）

- `XY-TEST-004 §14`、`XY-TEST-005 §7`：使用现有 `build-linux-011`（`fce5c6c`）补齐 `T-SPREAD-11/12` 剩余项、`T-REG-07/08`、`T-SET-10/12` 与 `T-SPREAD-14`（缺字特殊字符 + 章节内嵌图片）；**本轮无新增缺陷，无业务代码修改**。
- 新证据：`docs/test/evidence/linux-gui-20261230/xy-test-004/50_*.png`～`69_*.png`（20 张）。
- `T-SET-11`（可选故障注入）、外部字体导入、全部 Windows 真机项仍未覆盖；`LINUX-006` 待 `build-linux-012` 整体复测。

## 第四轮：build-linux-012 整体复测（2026-12-30 13:28）

- `XY-TEST-004 §15`、`XY-TEST-005 §8`、`XY-IMPL-079 §8`：`linux-build #12`（tag `build-linux-012`，commit `0fedbf3`）success（8m 59s），`ci #79` success（10m 27s）；产物 tar.gz SHA-256 `88586489…1dc3`、二进制 SHA-256 `379e2bcb…06c6d2`、built_at `2026-12-30T05:16:53Z`。
- 新构建整体复测通过：启动书架与数据迁移、`special` 缺字/特殊字符双页回归、`本地图片书` 章节内嵌图片双页回归、滚动模式与退出重启恢复（窗口约 537ms，偏移 455/1310 保持）；**`LINUX-006` 复验通过**：偏移 455 添加书签摘录从「第 8 段…」起取，书签列表「偏移 455 · 第 8 段…」，跨章跳转 742→455 正常回原偏移，无退回章首。
- 新证据：`docs/test/evidence/linux-gui-20261230/xy-test-004/70_*.png`～`78_*.png`（9 张）。
- **本轮无新增缺陷、无业务代码修改，已登记问题全部关闭**；`T-SET-11`、外部字体导入与全部 Windows 真机/平台专属项仍未覆盖。

## 第四轮补充：T-REG-11 网络书源导入（2026-12-30 13:55）

- `XY-TEST-004 §16`、`XY-TEST-005 §9`、`XY-IMPL-079 §9`：在 `build-linux-012`（`0fedbf3`）上补齐原先清单缺失的网络书源导入项并登记为 `T-REG-11`；通过 HTTP 夹具导入网络书源→搜索→详情/目录→加入书架→正文与内嵌图片→下一章，全链路 HTTP 200 且阅读页正常显示。
- 新证据：`docs/test/evidence/linux-gui-20261230/xy-test-004/79_*.png`～`87_*.png`（9 张）。
- **本轮无新增缺陷、无业务代码修改**；`T-SET-11`（可选故障注入）、外部字体导入与全部 Windows 真机/平台专属项仍未覆盖。

## 第四轮补充（二）：在线书源全链路（2026-12-30 14:12）

- `XY-TEST-004 §17`、`XY-TEST-005 §10`、`XY-IMPL-079 §10`：在 `build-linux-012`（`0fedbf3`）上补测并新增 `T-REG-12` 发现分类书单全链路（发现→书源→分类→小说→详情→加入书架→阅读→目录跳转→下一章）、`T-REG-13` 搜索小说全链路（搜索→结果→详情→加入书架→阅读→下一章）、`T-REG-14` 阅读换源（候选→切换→来源/目录/正文更新、进度保留、不产生重复旧书），全部通过。
- 新证据：`docs/test/evidence/linux-gui-20261230/xy-test-004/88_*.png`～`104_*.png`（17 张）。
- **本轮无新增缺陷、无业务代码修改**；清单口径更新为 7 组 75 项；`T-SET-11`（可选故障注入）、外部字体导入与全部 Windows 真机/平台专属项仍未覆盖。


## 第五轮：阅读设置与缓存成套复测及三缺陷修复（2026-12-30 15:15）

- `XY-TEST-004 §18`、`XY-TEST-005 §11`、`XY-IMPL-080`：在 `build-linux-012`（`0fedbf3`）隔离数据目录完成阅读设置与缓存成套复测（主题四色、字号/字距/行距/段距/缩进、对齐/页边距/自动翻页预览、字体下载、简繁、翻页模式、双页/装饰、重置、缓存设置、离线缓存），发现 `LINUX-007/008/009` 三项缺陷。
- 修复提交 `862ec2f`（字体注册表 active 收敛 + 字体目录 active 判定、阅读设置清缓存回调转发、离线缓存清理后刷新任务投影）与 `0b25589`（残留 Active 投影分支 + 字体目录单测），经 `build-linux-013` GUI 复验与最终 `build-linux-014` 回归验证；证据 `docs/test/evidence/linux-gui-20261230/xy-test-004/105_*.png`～`138_*.png`（34 张）。
- `ci #81` 首次失败仅因新增字体目录单测暴露残留 Active 分支仍投影「使用中」，由 `0b25589` 修复；不是产品功能回归。
- 仍未覆盖：`T-SET-11`（可选故障注入）、外部字体导入与全部 Windows 真机/平台专属项。


## 第六轮：UI 卡顿渲染与重绘专项（2026-12-31）

- 新增 `LINUX-010/011/012`：用户反馈桌面端「UI 界面操作卡顿」，进一步排查阅读页渲染器、重绘触发链路与高频 UI 事件开销。运行时基线（旧构建 `linux-build-014` 同级、Xvfb `:105` + llvmpipe 软件 GL + 隔离数据目录）确认书架/发现/源码管理空闲 0fps/0% CPU 无常驻连续重绘；分页翻页约 5 ticks/次；滚动 20 次事件约 61 ticks/0.61s；排版设置拖动「行间距」滑块约 26 个 pointer move 累计 187 ticks≈1.87s（每事件约 70ms CPU），为最强卡顿根因。
- 修复（`XY-IMPL-089`）：`LINUX-010` 滑块改为本地 `shown-step` 跟手、pointer up 仅一次 `changed(step)` 提交；`LINUX-011` 新增 `reader_scroll_render.rs`，滚动视口 16ms 单次定时器合帧、`scroll_reader_end` 冲刷最后一帧、`rebuild_*` 取消待触发帧、滚动条拖动改 400ms 节流保存；`LINUX-012` 选区矩形层仅在 `selection-active` 时条件实例化、字符模型仅在开始选词/滚动选区跟随时投影、页/视口几何改为 `std::mem::take` 移动、发现书源/分类菜单 30ms 常驻聚焦改为一次性 pending 补焦。
- 未改动项：hover 阴影与 femtovg 整场景重绘（原型要求 hover 阴影，无视觉确认不改）、`[profile.release] opt-level="s"` 与 `XY-PLAN-013 §6` 建议不一致（留构建性能专项）、`install_task_polling` 16ms 轮询（空闲 0fps 非根因且受 `XY-ARCH-011` 约定约束）。
- 本地轻量检查：fmt、`git diff --check`、`ui_gate`（`app.slint=750 行`，0/0）与桌面 `cargo check --offline` 通过；`engine_gate` 本任务引入的 `reader.rs` 超基线已消除，剩余 4 项属并行搜索/网络/浏览器工作区既有超线（未修改）。编译/构建按约定交由 GitHub Actions；运行时复验数据待新 Linux 构建补充。


### 第六轮复验（build-linux-015，2026-12-31）

- 构建：`build-linux-015`（tag `build-linux-015`，commit `510eafce7313fde46066b714c7919b07f14e42f1`，`built_at_utc: 2026-12-31T02:36:59Z`），产物 tar SHA-256 `85716d20…85d70`、二进制 SHA-256 `3633bc56…a7748`，与 `SHA256.txt` 一致。
- `LINUX-010` 复验：排版页行距 1.60→2.85 拖动约 25 个 pointer move，拖动本地跟手、松手单次提交，页面 1/3→1/5 屏，DB `reader.settings.line_height=2.85`；CPU 161 ticks（旧基线 187 ticks，llvmpipe 整窗重绘占主要剩余成本）。
- `LINUX-011` 复验：滚轮/正文拖动/滚动条点击均可推进进度并保存；快速连发 20 次滚轮（5ms 间隔）仅 15 ticks CPU、单秒 4 帧，进度 496→651（37.9%→49.7%）；退出重进恢复第二章 37.9%/字符 496。
- `LINUX-012` 复验：滚动模式长按选词「星」高亮与操作条正常，拖动扩选为「星阅阅读切片用于」正常；发现页三点菜单正常展示「管理书源…」与分组；空闲仍 0fps。
- 证据：`docs/test/evidence/linux-gui-20261231/xy-impl-089/`（`layout_before.png`、`layout_after.png`、`scroll_after.png`、`scroll_drag.png`、`scrollbar_click.png`、`scroll_burst.png`、`selection.png`、`selection_extend.png`、`discover.png`、`discover_menu.png`、`reopen.png`）。
- 仍未覆盖：Windows 真机（真实 GPU/DPI）复核；此前列出的 `T-SET-11`、外部字体导入与全部 Windows 真机/平台专属项仍未覆盖。
