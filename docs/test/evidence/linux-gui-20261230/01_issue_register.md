# Linux 桌面 GUI 实测问题登记（2026-12-30）

| 项目 | 内容 |
|---|---|
| 测试构建 | `linux-build-008` / run `52601712775` / commit `31cf5b2b21c6f55470b34982c4b65ef1f82303e9` |
| 测试记录 | [`XY-TEST-005`](../../../test/XY-TEST-005_GitHub_Linux构建桌面GUI实测记录_v1.0.md) |
| 修复方案 | [`XY-PLAN-027`](../../../plan/XY-PLAN-027_Linux桌面GUI实测问题修复方案_v1.0.md) |
| 证据目录 | `docs/test/evidence/linux-gui-20261230/` |
| 状态 | 已实施并通过 Linux GUI 复验（`LINUX-005d` Phase 1/2 均已完成；详见 `XY-IMPL-078`、`XY-IMPL-079`） |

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