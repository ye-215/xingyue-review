# XY-OVERVIEW-001：星阅项目总览、架构、流程与文档地图 v1.7

| 项目 | 内容 |
|---|---|
| 版本 | v1.7（2026-12-26 补记：UI 整合原型改造 `XY-PLAN-016` Phase 0–7 已全部完成（`XY-IMPL-045`～`052`，最新收口 `XY-IMPL-052`：三尺寸回归 33 张 `phase7-regression/`、前序 125 张有效、`app.slint=727`、`ui_gate` 0/0、切片 `cargo test` 23 passed/2 ignored；整合原型 `ui-prototype-paper-ink-integrated-v1.html` 已落地，剩余边界见 `XY-IMPL-052 §5`）；以下为 v1.7 原说明：2026-12-25 补充：VS-17～VS-21 完成、真实源 P1～P4 完成、UI 在线接口异步化完成；引擎文档按 Legado-with-MD3 开发文档校订 1；2026-12-26 补 `XY-PLAN-015` 字体/繁简确认与 `XY-DESIGN-006` 补充 1；2026-12-26 补 `XY-PLAN-015` 补充 2 全部决策确认与 `XY-DESIGN-006` 补充 2）；最新状态以 `00-项目文档总索引.md` v4.60、`XY-PLAN-013/014/015` 与 `XY-IMPL-027`～`037` 为准；后续见 `XY-PLAN-009`～`015` |
| 当前阶段 | 新基线 P1：**VS-01～VS-21 全部完成**（VS-21 词典查词按候选 A 落地，见 `XY-IMPL-026`）；后续无既定切片；**`XY-PLAN-008` P1～P4 已全部完成（见 `XY-IMPL-027/028/029/030`）：Host 双轨发现与正文三路路由、词典与订阅双轨、搜索页部分/全部失败提示+重试、友好错误文案、真实词典规则与 RSS/Atom 抓取、旧引擎兼容回归与本地回环端到端实测已落地；UI 在线接口异步化已完成两个增量（`XY-IMPL-031`：搜索/详情/目录/词典/订阅/首页/换源；`XY-IMPL-032`：Reader 打开/切章/目录/书签/重试/换源后打开，本地重排不触网）；剩余横切为连接级取消与主线程耗时/并发压测证据及架构门禁（`XY-PLAN-009` R-2/R-5）；已知边界：取消为代次丢弃非连接级中断、真实外网/跨平台未验证、订阅媒体扩展未映射、词典规则仅旧子集**；后续 1.0 收口、平台/Android、XY-IR 与产品候选已拆为 `XY-PLAN-009`～`012`（规划中/未立项）；Windows W1 基础与 `W1-R` 整改已完成。旧 `apps/android` 分支保留但不作为新基线依据 |
| 验证基线 | 新基线五个 crate **172 passed**（Core 32 / Data 16 / Platform 30 / Feature 10 / Host 84）；根 workspace **310 passed**；`apps/reader-slice` 构建通过（零告警）、**18 项**单测通过；`tools/ui_gate.py` 通过（`app.slint=686`，上限 760）；两个 workspace `cargo fmt --check` 通过 |
| 唯一入口 | `00-项目文档总索引.md`（本版原同步 v4.60；最新状态以索引 v4.75 与 `XY-IMPL-052` 为准） |
| 活跃执行计划 | `XY-PLAN-006 v1.1`（新基线剩余切片）+ `XY-PLAN-007 v1.3`（VS-16～VS-21 约束与实施方案）+ `XY-PLAN-008 v1.0`（真实源接入准备，P1～P4 全部完成）+ `XY-PLAN-009`（1.0 发布收口，待启动）+ `XY-PLAN-010`（平台验收/Android 立项，待启动）+ `XY-PLAN-012`（产品候选，未立项）+ `XY-PLAN-013 v1.0（补充 3）`（新引擎目标架构，已立项）+ `XY-PLAN-014 v1.0（补充 1）`（1.0 前引擎切片，E0、E1 完成，待确认 E2）+ `XY-DESIGN-005 v1.0`（W1 桌面端）+ `XY-PLAN-015 v1.0（补充 2）`（排版“内置优先+单一真源”与字体改造，方案已确认未启动：D1=A 页图路线、D2 薄规则、D4 字距 0–0.5em、D5 滚动模式要做并纳入独立 Phase 7、D6 章首标题居中/换行左对齐+1.5em、F1 导入字体保留且去掉授权提示，与 M5-4 串行）；`XY-PLAN-011` 已归档（被 013/014 取代） |

## 1. 定位与边界

- **是什么**：兼容 Legado 3.x 生态的跨平台原生阅读器；**Rust 共享无头核心 + 每端独立 UI 壳 + 自研中文排版 + Material 3**。
- **当前新基线**：`crates/xy-reader-core|data|platform|feature|host` + `apps/reader-slice`（Slint 开发壳）；旧 `xy-*` 与 `apps/android` 只作迁移来源/历史保留。
- **不是什么**：不内置任何书源或书籍内容；不承诺 100% 兼容；不支持 WebView 登录态/验证码绕过/RAR/非对称签名（C3）。
- **平台顺序**：先以 `apps/reader-slice` 打通共享核心与纵向切片，当前推进 Windows 桌面 W1；Android 新基线壳需独立立项；不把旧 Android 壳能力当作新基线证据。

## 2. 已确认决策（不要重复讨论）

| 决策 | 内容 | 依据 |
|---|---|---|
| 许可 | GPL-3.0-or-later | ADR-0001 |
| 语言 | 全 Rust 核心；Go 只做兼容性工具链，不进安装包 | ADR-0002 |
| 排版/渲染 | Parley/HarfRust + vello_cpu 优先（旧基线验证）；平台排版按端口接入 | ADR-0005 |
| EPUB | 受控最小解析器方向，不引入 ebook-rs | ADR-0006 |
| 规则引擎 | 外部保留 Legado 方言，内部 XY-IR；按 `XY-ADR-0012/0013` 与 `XY-PLAN-013/014` 实施（E0、E1 完成，待确认 E2）；`XY-SPEC-005 v0.2（校订 1）` 为前端/执行规格 | ADR-0008（加注）、ADR-0012、ADR-0013、SPEC-005、COMPAT-001 v0.5（补充 1） |
| 多平台分档 | 标准档骨架 + 严格档共享核心 + 轻量档边缘；旧代码棘轮迁移 | ADR-0010、ARCH-004 |
| 多平台 UI | 共享无头核心 + 薄 Binder + 每端独立 Shell；业务状态归 Feature，路由/布局/主题归平台 | ADR-0011、ARCH-008 |
| 数据基线 | 新基线独立迁移序列 `0001`～`0011`；用户权威数据与缓存分离 | SPEC-007 v2.1 |
| 当前推进 | 新基线 VS-01～VS-21 已完成；`XY-PLAN-008` D1/D2/D3 已采纳，P1～P4 全部完成（Core/Data 契约 + Platform `source_bridge`/`QuickJsEvaluator`/`RealDictionaryExecutor`/`RealFeedFetch` + Host 双轨/三路正文/词典订阅双轨 + 搜索失败提示/重试 + 旧引擎兼容回归，`XY-IMPL-027`～`030`），本专项收口；UI 在线接口异步化两个增量均已完成（`XY-IMPL-031`：搜索/详情/目录/词典/订阅/首页/换源；`XY-IMPL-032`：Reader 在线路径）；下一步待用户确认启动 `XY-PLAN-009` 1.0 发布收口；后续已拆为 `XY-PLAN-009`（1.0 收口）、`XY-PLAN-010`（平台/Android）、`XY-PLAN-011`（XY-IR）、`XY-PLAN-012`（产品候选），均未启动；旧 Android 线不作为约束 | 用户 2026-12-25 |

## 3. 当前真实状态（截至 2026-12-25）

| 能力 | 状态 | 说明 |
|---|---|---|
| 共享核心五层 | ✅ | `xy-reader-core/data/platform/feature/host`；新基线五个 crate 172 测试，根 workspace 310 测试 |
| 垂直切片 VS-01～VS-21 | ✅ | VS-01～VS-16 见 `XY-IMPL-001`～`016`/`021`；VS-17 见 `XY-IMPL-022`；VS-18 见 `XY-IMPL-023`；VS-19 见 `XY-IMPL-024`（应用外观基础设置）；VS-20 首页补缺见 `XY-IMPL-025`（今日目标/进度/清除、14-1 保旧、14-3 `source_key`、14-4 失败不跳转、07-3 最近阅读 ≤3、本地日期重建与偏移标记）；VS-21 词典查词见 `XY-IMPL-026`（候选 A 长按按字选词 + 操作条「复制｜查词」、词典六态浮层与夹具执行器；无新表/迁移） |
| 新基线 UI 壳 | ✅ | `apps/reader-slice` 可构建（零告警）；R-2a～R-2e 完成，`navigation/layout/shell/theme/pages/components/bindings` 已拆分；`R2-02` 根壳页面模型分组完成（`app.slint` 819→623→630→648→660→686，9 个页面 global，门禁上限 760）；`Theme` 动态深浅色/字体缩放与选区/操作条 token，维护页临时「应用外观」区块、首页今日目标卡片（`HomeUi` 13 属性/12 回调）、阅读页 `ReaderText`/`ReaderDictionarySheet`（`ReaderUi` 62 属性/40 回调）；`async_tasks.rs` 固定工作池/结果队列/轮询/请求代次（含 `reader_load` 共 9 个槽）；切片 18 项单测通过 |
| 剩余计划切片 | ✅ | 无（VS-16～VS-21 全部完成；`XY-PLAN-006` 既定切片清零）；真实源接入 `XY-PLAN-008` P1～P4 已完成；剩余横切为连接级取消与主线程耗时/并发压测证据及架构门禁（`XY-PLAN-009` R-2/R-5），不属切片编号 |
| W1 桌面端 | ✅ | 按 `XY-DESIGN-005` 实现窗口默认/最小尺寸与尺寸记忆、动态断点、Rail/侧栏/双栏、桌面快捷键；`W1-R` 整改与遗留收口见 `XY-IMPL-020 §11/§12`、`XY-IMPL-022` |
| 在线源/真实规则引擎 | 🟡 | `XY-PLAN-008` P1～P4 已把旧 `xy-source/rule/js/net` 经 Platform `source_bridge` 接入新基线（发现/正文/词典/订阅）；2026-12-25 完成 `XY-PLAN-014` E0/E1 及 `XY-IMPL-033`（文档闸门、200 源夹具、基准、`engine_gate.py`、S-1/S-2），并完成 MD3 开发文档对照校订（E2 待确认）；真实外网/自签证书/Windows/Android 未验证，在线入口均已由 `XY-IMPL-031/032` 迁出 UI 线程（取消为代次丢弃非连接级中断） |
| 架构门禁/CI | 🟡 | `XY-ENG-002 v1.0` 已定原则与检查项；切片级 `tools/ui_gate.py` 已落地（`app.slint` 上限 760，实测 686；含禁硬编码颜色/字号规则），其余自动检查/CI 尚未接入 |
| 旧 Android 分支 | 历史保留 | `apps/android`、`XY-PLAN-005` 保留用于追溯；不参与新基线设计与验收 |

## 4. 架构总览

```text
apps/reader-slice（Slint UI 壳；后续 apps/<platform>）
        │  Binder / AppState / callback（R-2 后拆 Shell + RouteHost）
        ▼
ReaderSliceHost（xy-reader-host：组装、版本、时钟、注入）
        │
        ▼
Feature（xy-reader-feature：页面状态机，XxxState/命令，无 UI/DB 依赖）
        │ 只依赖 Core 端口与用例
        ▼
Core（xy-reader-core：领域模型、端口、UseCase、错误）
        ▲
        │ 实现端口
Data（xy-reader-data：Repository、数据源端口、缓存/导入适配）
        ▲
        │ 实现 Store/数据源端口（窄边，见 ARCH-009 §2.2）
Platform（xy-reader-platform：SQLite、文件 Blob、排版、时钟、未来网络/JS/平台能力）
```

- **依赖方向**：`apps → host → feature → core`；`host → data/platform`；`data → core`；`platform → core/data(端口)`。禁止反向、跨 Feature 直连、UI 直访存储/网络；
- **UI 边界**：业务状态/快照归 Feature，路由栈、布局类别、Theme、PageUiState、临时 Effect 归平台 Shell；共享 UI 契约见 `XY-SPEC-003 v1.4 §2.13`（含 VS-21 `Overlay::ReaderDictionary` 优先级 7 与 `ReaderUi` 62 属性/40 回调）；
- **平台能力**：现状矩阵与降级见 `XY-ARCH-009 v1.0`；未实现能力不得暴露死入口；
- **源与规则**：目标分层、JS 沙箱、失败/缓存/并发边界见 `XY-ARCH-010 v1.1（补充 1）`；1.0 前按 `XY-PLAN-014` E2–E5 做新引擎；MD3 开发文档对照边界见 `XY-COMPAT-001 v0.5（补充 1）§12.6` 与 `XY-SPEC-005 v0.2（校订 1）§4.1`；
- **横切约束**：线程、取消、错误、日志、性能预算、安全底线见 `XY-ARCH-011 v1.0`。

## 5. 流程（新基线）

```text
需求/缺口 → 对照 DESIGN-004/ARCH-005 判断主路径与优先级
  → 设计：更新对应 ARCH/SPEC/DESIGN（或先出切片小设计）
  → 实现：只在新基线 crates/xy-reader-* 与 apps/reader-slice 推进
  → 验证：fmt + 测试 + 构建；按平台/切片要求补人工或真机验收
  → 记录：XY-IMPL-* + 索引快照/文档地图；必要时归档旧版
  → 下一步：按 XY-PLAN-006 顺序继续
```

- 新基线任务状态以 `XY-PLAN-006` 与实现记录为准；索引只放快照与地图；
- 文档被替代即移入 `docs/archive/` 并在 `docs/archive/README.md` 登记；活动目录不保留同编号多版本；
- 架构/接口/目录变更先改文档再改代码；例外按 ADR 记录范围、原因与退出条件。

## 6. 架构与文档地图（现行）

| 类别 | 文档 | 作用 / 状态 |
|---|---|---|
| 唯一总索引 | `00-项目文档总索引.md` | v4.63；快照、文档地图、维护规则 |
| 项目总览 | `XY-OVERVIEW-001 v1.7` | 本文件 |
| 总体设计 | `XY-DESIGN-001 v2.2` | 项目总体设计（历史/总纲，细节以新基线文档为准） |
| 页面主路径 | `XY-DESIGN-004 v1.2` | 页面功能分层、P0–P2、VS-16～VS-21 映射 |
| MD3 全界面 | `XY-DESIGN-003 v0.4` + 原型 | 28 全屏 + 13 浮层目标页面地图 |
| 桌面自适应 | `XY-DESIGN-005 v1.0` | W1 窗口/断点/导航/双栏/快捷键/验收；2026-12-26 补充 4 项导航 + 账户菜单、三页双栏确认并整合入现行原型 |
| 纸墨阅读设计 | `XY-DESIGN-006 v1.0（补充 3）` | 纸墨阅读 UI 依据；§1.1 字体选择/繁简/导入字体保留；§1.2 章首标题居中与换行左对齐；§1.3 滚动模式纳入 Phase 7 规划；§4.8 VS-21 选词查词（候选 A）；§4.9 换源当前实现边界；§7 当前实现边界 |
| 整合交互原型 | `ui-prototype-paper-ink-integrated-v1.html` | 现行交互视觉参考（不替代 ARCH-008 + DESIGN-005/006，不接后端）；桌面导航 + 双栏 + 阅读页当前实现 + 各浮层；换源按当前 `ReaderPage.slint` 对齐（`XY-IMPL-043`） |
| 结构体系 | `XY-ARCH-003 v1.1` | 5 层 + 2 类基础资产；参考结构原则 |
| 分档与共享边界 | `XY-ARCH-004 v1.0` + `ADR-0010` | 标准/严格/轻量分档；`platform→data` 口径见 ARCH-009 §2.2 |
| 主路径边界 | `XY-ARCH-005 v1.2` | 页面/Feature/Core 端口/数据归属/P1-P2 边界 |
| 垂直切片示例 | `XY-ARCH-006 v1.0` | 阅读续读端到端示例 |
| 目录与模块 | `XY-ARCH-007 v1.2` | 新基线目录树、拆分标准、R-2 目标目录 |
| 多平台 UI | `XY-ARCH-008 v1.0` + `ADR-0011` | 共享核心/薄 Binder/独立 Shell、路由/状态/布局 |
| 平台能力矩阵 | `XY-ARCH-009 v1.0` | 各平台能力现状、归属层、降级与验收 |
| 源与规则执行 | `XY-ARCH-010 v1.1（补充 1）` | 源生命周期、规则/JS 沙箱、并发/缓存/失败/迁移；MD3 对照边界 |
| 横切非功能 | `XY-ARCH-011 v1.0` | 线程、取消、错误、日志诊断、性能、安全底线 |
| 代码与命名 | `XY-ENG-001 v1.0` | 领域术语、命名、文件/数据库/多语言规范 |
| 架构门禁 | `XY-ENG-002 v1.0` | 依赖/纯度/UI 边界检查、棘轮、例外与 CI 阶段 |
| 数据设计 | `XY-SPEC-006 v1.0`、`XY-SPEC-007 v2.1` | 数据库设计、主路径数据基础、端口与迁移 |
| 接口契约 | `XY-SPEC-003 v1.4` | 核心 trait、Phase1a 旧契约、§2.12 新基线端口、§2.13 UI 契约 |
| 兼容/规则 | `XY-COMPAT-001 v0.5（补充 1）`、`XY-SPEC-005 v0.2（校订 1）` | Legado 兼容基线与 C2 清单（§12.6 MD3 文档差异）；XY-IR 现行草案与 §4.1 对照范围 |
| 切片计划 | `XY-PLAN-006 v1.1`、`XY-PLAN-013 v1.0（补充 3）`、`XY-PLAN-014 v1.0（补充 1）`、`XY-PLAN-015 v1.0（补充 2，排版/字体专项，方案已确认未启动）` | VS-16 起顺序、新引擎目标架构、1.0 前 E0–E6 切片（E0/E1 完成，E2 待确认） |
| 实现记录 | `XY-IMPL-001`～`033`、`XY-AUDIT-001` | 已完成切片、复核与整改证据（E1 文档闸门/夹具/门禁见 `XY-IMPL-033`） |
| 发布/运行 | `XY-RUNBOOK-001 v0.2`、`XY-TEST-003 v0.1` | 构建/发布/故障手册；T24 引擎复测报告 |
| 决策记录 | `XY-ADR-0000 v1.3` 及 ADR-0001/0002/0005/0006/0008/0009/0010/0011 | 已接受决策索引 |
| 归档 | `docs/archive/README.md` | 只读历史版本 |

## 7. 下一步

1. **VS-21 词典查词（P1，已完成）**：用户确认候选 A（长按按字选词 + 就近操作条「复制｜查词」，复制保留）；Core/Data/Feature/Host/Overlay/UI 全链路与 `XY-IMPL-026` 已交付，`XY-DESIGN-006 §4.8`/`XY-DESIGN-007`（归档）/`XY-SPEC-003/004`/`XY-ARCH-005/007/008` 已同步；测试 138/276/16、`app.slint=686`、证据 `docs/test/evidence/vs-21/` 18 张；边界见 `XY-IMPL-026 §8`（夹具执行器、字符级选区、结果区暂无内部滚动、`≤640` 未实测）。
2. **真实源接入准备 P0～P4（已完成，见 `XY-IMPL-027/028/029/030`）**：`XY-PLAN-008` D1/D2/D3 已采纳；Core/Data 源端口与 `SourceFailure`/`SourceFailed`/`DataError::SourceFailure` 契约、Platform `source_bridge` 适配（`LegacySourceDiscovery`/`LegacyChapterSource`）+ `QuickJsEvaluator` JS 规则、Host `CompositeBookDiscovery` 双轨发现（启用真实文本源只走真实，否则夹具，失败不回落）+ `HostChapterSourceRouter` 本地/夹具/在线三路正文、Core/Feature 友好错误文案（仅按 `kind`、不暴露 snippet/规则/请求）、`SearchState::Partial` 与搜索页部分/全部失败提示+重试（保留关键词）已落地；本地回环 HTTP 集成测试 2 项（生产 HttpClient+QuickJS 全链路、换源失败保留旧源、部分/全部失败不回落夹具）与 Xvfb 1280×800/720×520 实测（`docs/test/evidence/p3/` 6 张）；**P4 落地**（`XY-IMPL-030`）：Platform `RealDictionaryExecutor`（`http(s)` GET 模板 `{q}`/`{{key}}` + `java_url_encode` + 旧 `xy-rule` 显示规则 + QuickJS；15s/2 次/4MB；失败单句不泄 snippet）与 `RealFeedFetch`（旧 `xy-net` HTTP + `xy_net::parse_feed` 解析 RSS 2.0/Atom 1.0/RDF；20s/2 次/8MB；相对链接/正文/时间/类型映射）；Host `CompositeDictionaryExecutor`/`CompositeFeedFetch` 双轨（`fixture://dict`/`fixture://` 走夹具，真实失败不回落）；`RefreshSubscription` 失败状态记 `user_message()` 并保留旧条目/已读/进度；Platform 直接依赖 `xy-rule`；Host 回环集成测试 2 项（词典规则/未命中/500/夹具无网络短路；RSS/Atom 成功、500/坏 XML 保留旧条目与已读进度、不回落夹具）；Go 工具链与 `compat-scan` 复跑与归档一致；P4 当时测试 **171/309/16**（现为 **172/310/18**）；`XY-ARCH-009` 网络/规则/订阅行保持 Linux 🟡；**已知边界：UI 异步化两个增量已覆盖搜索/详情/目录/词典/订阅/首页/换源与 Reader 打开/切章/目录/书签/重试/换源后打开（`XY-IMPL-031`/`032`）；连接级取消与主线程耗时/并发压测未做；真实外网/自签证书/Windows/Android 未验证、订阅 `enclosure`/`media:*` 未映射、词典显示规则仅旧规则子集**。
3. **门禁落地**：按 `XY-ENG-002` 在 `tools/ui_gate.py` 基础上扩展到其余层，再落 CI（纳入 `XY-PLAN-009` R-5）。
4. **后续规划**：`XY-PLAN-009` 负责 1.0 发布质量收口（验收集/性能/安全/数据/CI/发布工程）；`XY-PLAN-010` 负责 Windows 实机验收、Android 新基线立项（需用户确认）与既有 UI 待优化；`XY-PLAN-011` 已归档（被 `XY-PLAN-013/014` 取代）；`XY-PLAN-013` 为新引擎目标架构（已立项）；`XY-PLAN-014` 为 1.0 前引擎切片（E0、E1 已完成，待用户确认进入 E2）；`XY-PLAN-012` 为 1.0 后产品能力候选（未立项，不阻塞当前计划）。
5. **Windows 实机验收**：真实 Windows 窗口管理器/DPR/多显示器复核仍按 `XY-PLAN-010` T-1 执行（当前以 Xvfb + Openbox 虚拟显示器证据为准）。
6. **UI 在线接口异步化（已完成两个增量，见 `XY-IMPL-031`/`XY-IMPL-032`）**：`async_tasks.rs` 固定工作池/结果队列/16ms 轮询/9 个请求代次槽；搜索、详情加载、目录更新、词典查词/重试、订阅刷新、首页推荐、换源候选与确认在前一切片迁出；Reader 打开/指定章节打开/上一章/下一章/目录与书签跳转/当前章重试/换源后打开在本切片迁出，同书跳转提交前保留旧页、失败不改当前章，设置/视口重排只作用于内存正文；切片 18 项测试通过；**下一步（R-2）：补连接级取消与并发/主线程耗时证据**。

## 8. 风险与约束（摘要）

- 新基线真实在线源/JS 已通过 `XY-PLAN-008` P1～P4 接入（发现、正文、词典、订阅），但仅 `127.0.0.1` 本地回环与 P3 桌面实测；真实外网/HTTPS/自签证书/Windows/Android 未验证，UI 异步化两个增量已覆盖搜索/详情/目录/词典/订阅/首页/换源与 Reader 在线路径（`XY-IMPL-031`/`032`），但取消为代次丢弃非连接级中断、未做耗时压测、真实外网/跨平台未验证，不按全平台完成对外描述；
- 书架换源 UI 当前仅验证空候选提示（示例源无备用源），真实切换由 Host 测试覆盖；信息面板加入时间固定 UTC+8 格式化；
- 订阅源网格按可用内容宽度分 3/2/1 列，960/1280 双栏嵌入左栏实测单列（不宣称 2/3 列）；未新增未读数统计；
- VS-18 缓存统计/清理只覆盖 `content_cache_entries` + Blob（不含 `cache_entries`）；`Other` 未知类型仅展示不单清；无配额/自动淘汰；最近访问按系统本地时区显示；
- VS-19 仅落地 S14/S21 基础子集（主题三档/全局字体缩放三档/封面开关/书架密度）；系统主题 Windows 注册表路径未在 Windows 目标实编/实机验证，Linux/Android 未接按 `Unknown→浅色` 且不监听系统事件；封面仅本地路径/`file://` 加载，远程封面占位；应用外观区块暂挂 `MaintenancePage`；不改阅读正文主题/字号；
- VS-20 仅覆盖 PLAN-006 范围，不宣称 P4 全量（连续天数卡片与「关闭显示首页」开关待确认）；不监听运行中时区/午夜事件，时区切换以启动/恢复备份/进首页或刷新为检查点；14-4 由 `open_reading_inner` 守卫+Binder+缺章书实测锁定（未单列 Binder 单测）；960/720 紧凑导航中文标签换行为既有 `AppNavigation` 待优化项；
- VS-21 词典查词已接 P4 真实规则执行器（`http(s)` GET 模板 + 旧 `xy-rule` 显示规则 + QuickJS，失败单句可读不泄 snippet、不伪造释义），`fixture://dict` 的「星阅」「剑」「剑意」仍走夹具；显示规则仅旧规则子集，不支持 POST/Cookie/Header；选区为字符粒度（非分词/词级）；词典结果区未做内部滚动（失败规则很多时可能超出最大高度）；`≤640px` 紧凑布局未在桌面实测（窗口最小宽 720）；底栏/三点菜单不新增项；
- 订阅真实抓取已接（P4 `RealFeedFetch` RSS 2.0/Atom 1.0/RDF），但仅本地回环验证；`enclosure`/`media:*` 未映射（`cover_url`/`media_url=None`），媒体条目仅文字说明、不宣称媒体播放可用；`fixture://` 夹具源仍保留；
- Windows 文件/渲染/DPI/快捷键未在目标平台验证；平台能力矩阵中标 ⬜ 的能力不得暴露死入口；
- 部分旧实现记录仍引用其成文时的旧版本，属于历史引用；现行版本以 `00-项目文档总索引.md` 文档地图为准。

## 9. 变更记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-23 | v1.4–v1.6 | 旧 Android/Alpha 线快照与文档地图（已归档） |
| 2026-12-24 | v1.7 | 切换新基线口径：更新状态为 VS-01～VS-15 完成/VS-16～21 与 W1 待执行；补 ARCH-009/010/011、ENG-002、ADR-0010/0011；更新架构总览、文档地图与下一步；旧 Android 线标为历史保留 |
| 2026-12-25 | v1.7（补充） | 状态同步至 VS-17 完成：更新阶段/验证基线/真实状态/下一步；登记 R-2、W1-R、`R2-02`（`app.slint` 623，上限 760）与 VS-17 边界；索引同步 v4.31 |
| 2026-12-25 | v1.7（补充） | 状态同步至 VS-18 完成：更新阶段/验证基线（89/227/12，`app.slint=630`）/真实状态/下一步（VS-19）；登记 `XY-IMPL-023` 与缓存维护边界；索引同步 v4.32 |
| 2026-12-25 | v1.7（补充） | 状态同步至 VS-19 完成：更新阶段/验证基线（106/244/12，`app.slint=648`）/真实状态/下一步（VS-20）；登记 `XY-IMPL-024` 与应用外观边界（S14/S21 基础子集、系统主题降级、封面范围）；索引同步 v4.33 |
| 2026-12-25 | v1.7（补充） | 状态同步至 VS-20 完成：更新阶段/验证基线（119/257/12，`app.slint=660`）/真实状态/下一步（VS-21 先选词入口评审）；登记 `XY-IMPL-025` 与首页补缺边界（P4 未全量、时区/午夜事件边界、14-4 锁定方式、紧凑导航待优化）；索引同步 v4.34 |
| 2026-12-25 | v1.7（补充） | 状态同步至 VS-21 选词入口评审中：登记 A/B 交互原型与 `XY-DESIGN-007 v0.1（评审稿）`；下一步改为等待用户确认候选与复制并列项，确认后更新 DESIGN-006/SPEC-004 再编码（未改实现代码）；索引同步 v4.35 |
| 2026-12-25 | v1.7（补充） | 状态同步至 VS-21 完成：用户确认候选 A，`XY-IMPL-026` 交付 Core/Data/Feature/Host/Overlay/UI 与 18 张证据；更新阶段/验证基线（138/276/16，`app.slint=686`）/真实状态/下一步/风险；登记 VS-21 边界（夹具执行器、字符级选区、结果区暂无内部滚动、`≤640` 未实测）；索引同步 v4.36 |
| 2026-12-25 | v1.7（补充） | 下一步启动：新增 `XY-PLAN-008 v1.0`（真实源接入准备与端口适配方案，方案评审中，待确认 D1/D2/D3），更新活跃执行计划/当前推进/下一步；未改生产代码；索引同步 v4.37 |
| 2026-12-25 | v1.7（补充） | 真实源接入准备 P1/P2 完成同步：`XY-PLAN-008` D1/D2/D3 已采纳并落地 Core/Data 契约、Platform `source_bridge`（无 JS、零外网 mock 测试）与切片依赖收紧，新增 `XY-IMPL-027`；更新验证基线 163/301/16、阶段/当前推进/下一步/实现记录；索引同步 v4.38；P2b/P3/P4 与真实外网未完成 |
| 2026-12-25 | v1.7（补充） | 后续规划文档化：新增 `XY-PLAN-009`（1.0 发布收口与质量验收）、`XY-PLAN-010`（平台验收与 Android 新基线立项）、`XY-PLAN-011`（XY-IR 与新规则引擎演进）、`XY-PLAN-012`（1.0 后产品能力候选清单）；完成分工/重叠复核（词典体验归 012 P-10、Windows 实机验收归 010 T-1）；更新阶段/活跃计划/当前推进/下一步；索引同步 v4.39；四份文档均未启动/未立项 |
| 2026-12-25 | v1.7（补充） | 真实源接入准备 P2b 完成同步：Platform 生产路径注入 `QuickJsEvaluator`（3s/64MB、每任务隔离 Runtime），`@js:` 全阶段、异常→`Script`、取消/外层超时优先与 3 项 JS 测试落地，新增 `XY-IMPL-028`；更新验证基线 166/304/16、阶段/活跃计划/当前推进/下一步/实现记录；索引同步 v4.40；P3/P4 与真实外网未完成 |
| 2026-12-25 | v1.7（补充） | 真实源接入准备 P3 完成同步：Host `CompositeBookDiscovery` 双轨发现与 `HostChapterSourceRouter` 三路正文、Core/Feature 友好错误文案、`SearchState::Partial` 与搜索页失败提示/重试、本地回环集成测试 2 项、Xvfb 1280×800/720×520 证据 6 张落地，新增 `XY-IMPL-029`；更新验证基线 169/307/16、阶段/活跃计划/当前推进/实现记录；索引同步 v4.41；P4 待做，UI 主线程同步调用边界与真实外网/跨平台未验证已登记 |
| 2026-12-25 | v1.7（补充） | 真实源接入准备 P4 完成同步：Platform `RealDictionaryExecutor`/`RealFeedFetch`、Host `CompositeDictionaryExecutor`/`CompositeFeedFetch`、`RefreshSubscription` 友好失败状态、Platform 直接依赖 `xy-rule`、Host 回环集成测试 2 项、Go 工具链与 `compat-scan` 复核与归档一致落地，新增 `XY-IMPL-030`；更新验证基线 171/309/16、阶段/活跃计划/当前推进/真实状态/下一步/实现记录；索引同步 v4.42；`XY-PLAN-008` P1～P4 全部完成，UI 主线程同步（词典/订阅并入）、真实外网/跨平台、订阅媒体扩展与词典规则旧子集边界已登记 |
| 2026-12-25 | v1.7（补充） | UI 在线接口异步化首切片完成同步：App Shell 固定工作池/结果队列/16ms 轮询/请求代次、Core 7 用例 `Clone`、Feature `prepare_*`/`apply_*_result` 与搜索/详情/目录/词典/订阅/首页/换源 Binder 迁移落地，新增 `XY-IMPL-031`；更新验证基线切片 16→17（171/309/17）、阶段/活跃计划/当前推进/真实状态/下一步/实现记录；索引同步 v4.43；`ReaderFeature` 在线打开/切章/重试与换源后打开新目录、压力/主线程耗时、取消连接级中断仍未完成并已登记 |
| 2026-12-25 | v1.7（补充） | UI 在线接口异步化 Reader 路径完成同步：Core `LoadChapter::reflow`、Feature 章节任务与 begin/finish 边界、UI `reader_load` 第 9 个代次槽 + `open_reading_async`、9 个打开调用点/切章/目录/书签/重试/换源后打开迁移落地，新增 `XY-IMPL-032`；更新验证基线 172/310/18、阶段/活跃计划/当前推进/真实状态/下一步/实现记录与边界（连接级取消与主线程耗时/并发压测未做）；索引同步 v4.46；`XY-PLAN-009` 前置同步调用边界清除 |
| 2026-12-25 | v1.7（补充） | 引擎文档按 Legado-with-MD3 开发文档校订 1：同步 `XY-SPEC-005 v0.2（校订 1）`、`XY-COMPAT-001 v0.5（补充 1）§12.6`、`XY-ARCH-010 v1.1（补充 1）`、`XY-PLAN-013 v1.0（补充 3）`、`XY-PLAN-014 v1.0（补充 1）`；更新规则引擎决策、在线源/规则状态、架构总览与文档地图（含 `XY-IMPL-033`、E0/E1 完成、E2 待确认）；索引同步 v4.51；未改生产代码 |
| 2026-12-26 | v1.7（补充） | 排版/字体专项方案登记：新增 `XY-PLAN-015 v1.0`（内置优先+单一真源、段距块叠放/首行缩进/章首标题块、系统默认+内置+导入字体、字体指纹缓存、Phase 0–7）；完成 `XY-SPEC-002`/`XY-ADR-0005`/`XY-ARCH-007/008`/`XY-DESIGN-006`/`XY-PLAN-014` 约束核对与冲突登记；索引同步 v4.58；未改生产代码，方案待确认未启动 |
| 2026-12-26 | v1.7（补充） | 字体/繁简确认同步：`XY-PLAN-015 v1.0（补充 1）`（三款字体按需下载不随包内置、约 61.3 MiB、OFL 1.1、SHA-256 校验；默认系统字体、缺字只回退系统默认；OpenCC `t2s`/`s2t`、`script_mode`/`script_convert` 默认关闭、不写回原文、偏移映射与缓存键）；`XY-DESIGN-006 v1.0（补充 1）` §1.1 字体选择弹层与繁简 UI；同步总索引 v4.59 与 README；未改生产代码，方案未启动 |
| 2026-12-26 | v1.7（补充） | 全部决策确认同步：`XY-PLAN-015 v1.0（补充 2）`（D1=A 页图路线、D2 薄规则、D4 字距 0–0.5em/默认 0、D5 滚动模式要做并列为独立 Phase 7、D6 章首标题 1.5×/700 不缩进/单行居中/换行整块左对齐/二级三级左对齐/`heading_gap_em` 1.5em、F1 导入字体保留且去掉授权提示；Phase 0–8）；`XY-DESIGN-006 v1.0（补充 2）` §1.2 标题样式、§1.3 滚动规划、§6 验收与 §7 落地口径；同步总索引 v4.60 与 README；未改生产代码，方案已确认未启动 |
| 2026-12-26 | v1.7（补充） | UI 架构审计整改同步：新增 `XY-IMPL-040 v1.0`，发现/订阅/书源 Expanded+ 双栏、route5 重复挂载修复、字体/设置浮层栈与 Esc 逐层关闭、字体弹层自适应与键盘可访问、顶层五项导航；`app.slint=667`、切片 19 passed、`ui_gate` 通过；截图证据 `docs/test/evidence/ui-audit-fix-20261226/`；遗留页面全局直读/字体元数据硬编码与 Compact 实机复验 |
| 2026-12-26 | v1.7（补充） | 页面数据边界专项同步：新增 `XY-IMPL-041 v1.0`，DiscoverPage/DiscoverPanels/ExploreBooksPage 移除 ExploreUi 直读并新增 DiscoverRoute 装配层，字体名称/版本/URL/SHA-256 等元数据迁至 Rust `font_catalog` 投影；`app.slint=668`、切片 20 passed、`ui_gate` 通过；Compact 560×780 实机复验（临时放宽最小宽度后恢复 720）；证据 `docs/test/evidence/ui-data-boundary-20261226/`；索引同步 v4.61；关闭 XY-IMPL-040 页面边界/字体元数据/Compact 三项遗留 |
