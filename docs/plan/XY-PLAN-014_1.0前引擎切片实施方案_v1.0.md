# XY-PLAN-014：1.0 前引擎切片实施方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-PLAN-014 v1.0（补充 1：按 `XY-SPEC-005 v0.2（校订 1）` 修正规则语法与 MD3 文档对照口径） |
| 日期 | 2026-12-25 |
| 状态 | **已启动（2026-12-25 用户确认启动；E0–E5 已完成，待用户确认进入 E6；2026-12-25 完成 MD3 文档对照校订、E2 规则层、E3 JS 层、E4 网络层与 E5 源引擎/Host 切换落地，见 `XY-IMPL-036`/`XY-IMPL-037`）**：把 `XY-PLAN-013` 的新引擎目标架构裁剪为 1.0 前可落地的最小切片（阅读/发现/书源主链路的引擎内核替换；UI、存储、排版、备份、词典、订阅、本地书保持现状）；E0 四项核查已通过（§12 启动记录），尚未改任何生产代码 |
| 性质 | 实施计划（不占 VS 编号）；`XY-PLAN-013 §11.1` 1.0 前切片的执行文件，与 `XY-PLAN-009`（1.0 发布收口）配套使用 |
| 上位依据 | `XY-PLAN-013 v1.0（补充 2）`（D1–D4、§4–§7、§9、§10 的 M0–M4 子集、§11.1）；`XY-PLAN-009 v1.0（增补 1）`（R-1～R-7） |
| 直接约束 | `XY-ARCH-005/007/008/009/010/011`、`XY-DESIGN-005/006`（UI 零改动）、`XY-SPEC-003/004/005/006/007`、`XY-COMPAT-001`、`XY-ENG-001/002`、`XY-IMPL-031`、`XY-ADR-0008/0010/0011` |
| 事实基线（2026-12-25，含 `XY-IMPL-032` 同步） | 新基线五 crate **172**（Core 32 / Data 16 / Platform 30 / Feature 10 / Host 84）、根 workspace **310**、切片 **18**、`app.slint=686`（冻结上限 760）、根 workspace members **18**；UI 在线接口异步化已完成两个增量：`XY-IMPL-031`（首切片）+ `XY-IMPL-032`（Reader 打开/切章/目录/书签/重试/换源后打开已迁出主线程，`RequestGenerations` 9 个代次槽）；旧引擎四件 `xy-js 9122 + xy-source 3251 + xy-rule 2238 + xy-net 841 = 15452` 行（`XY-PLAN-013 §3.2`） |
| 与 `XY-PLAN-011` 关系 | 沿用 `XY-PLAN-013`：以新引擎路线取代 `XY-PLAN-011` 的规则引擎范围；E1 创建 `XY-ADR-0012` 并把 `XY-PLAN-011` 标为归档，不按 I-0～I-6 并行开发 |
| 一句话 | **1.0 = 旧壳（UI、存储、排版、备份、词典、订阅、本地书）+ 新引擎内核（`xy-reader-model`、`rule`、`js`、`net`、`source`）** |
| 阅读顺序 | §1 摘要 → §3 范围切分 → §5 阶段 E0–E6（每步含核查）→ §6 文档闸门 → §7 Go/No-Go → §9 与 013 的差异 |

---

## 1. 摘要

1. **切什么**：只把"书源在线引擎"四件（规则、JS、网络、源运行时）和它们依赖的模型/端口换成新内核；UI、SQLite 存储、排版、本地书、备份、词典、订阅、阅读统计、书签、外观、书源管理全部保持现状。
2. **怎么切**：7 个阶段 **E0–E6**：E0 启动与范围冻结 → E1 文档闸门 + 夹具/基准/门禁 → E2 `xy-reader-rule` → E3 `xy-reader-js` → E4 `xy-reader-net` → E5 `xy-reader-source` + Host 装配切换 + Reader 异步路径回归与耗时验证 → E6 1.0 发布衔接与 Go/No-Go。每阶段按"动作 → 核查清单 → 退出条件 → 回退"推进，前一阶段未退出不得进入下一阶段。
3. **不切什么**：1.0 前不做 013 的 M5（`store`/`text`/`local`/`render` 迁移、`platform/browser`、`app` 合并、`apps/*` 改名、`apps/xy-doctor`）；不做 L1 桌面 TLS 指纹档（`wreq`）/L2 WebView 回注/L3 外部 solver；不做 `concurrentRate` 数据库类型变更；不改任何 `.slint` 文件与 `XY-DESIGN-005/006` 交互；TTS/朗读（`XY-PLAN-012` P-06）、WebDAV（P-04）、备份扩展（P-12）、词典增强（P-10）、订阅增强（P-05）等一律 1.0 后。
4. **回退安全**：新/旧引擎在 Host 装配层用内部 `EngineBackend { Legacy, Native }` 二选一；不新增数据库迁移（schema 保持 v11）、不改 UI 文件，切回旧引擎不需要回滚数据。
5. **防 1.0 延期**：在 1.0 发布准入前设 **G0 引擎 Go/No-Go**（§7）；等价验收或基准任一项不达标即 No-Go：1.0 按现状旧引擎照常发布，新引擎留给 1.1，不阻塞发布。
6. **文档先行**：E1 关闭 `XY-PLAN-013 §12.2` 中与 1.0 切片有关的全部冲突（冲 7 条 + 张1/张3/张4 + 缺2/缺4，见 §6），新建 `XY-ADR-0012`、`XY-ADR-0013`；未完成前不写引擎生产代码。

### 1.1 本计划的执行口径（K1–K6）

| 编号 | 决策 | 说明 |
|---|---|---|
| K1 | 1.0 前只新增 5 个引擎 crate：`xy-reader-model`（从 `xy-reader-core` 拆出）+ `xy-reader-rule` + `xy-reader-js` + `xy-reader-net` + `xy-reader-source` | 其余 6 个目标 crate（`store/text/local/render/platform` 改造、`app`）与 3 个 `apps/*` 1.0 后 M5 做 |
| K2 | 旧引擎四件（`xy-rule/js/net/source`）与 `platform::source_bridge` 1.0 前**保留**（回退路径 + 词典/订阅的现状实现） | 对 013 §4.1.5"替换即删旧"的时点调整：1.0 前不删，1.0 后随 M5 删除；已写入 013 §11.1 |
| K3 | 1.0 前不加/不改任何数据库 schema（schema v11 不动，无 `0012+` 迁移） | `concurrent_rate` 的 `INTEGER/TEXT` 定论与 `xy-reader-store` 收拢后置；新 net 只做解析函数与单测，不改存储格式 |
| K4 | 不改 `apps/reader-slice/ui/**`，不改 `XY-ARCH-008`、`XY-DESIGN-005/006` 的视觉/交互/路由/浮层 | `app.slint=686` 不变（上限 760）；UI 桥沿用已完成的 `XY-IMPL-031`/`XY-IMPL-032`（固定工作池 4 线程、队列 256、16ms 轮询、`RequestGenerations` 9 个代次槽），E5 不改 UI 桥，只验证与新引擎对接；确需新控件时停下按 UI 流程另行确认 |
| K5 | Reader 在线路径沿用 `XY-IMPL-032` 已完成的异步边界（`begin_*/finish_*` 与 `open_reading_async`），E5 不重复实现 | 只验证新引擎接入后：主线程不阻塞、过期结果按 `reader_load` 代次丢弃、失败保留旧章/旧进度、加载/失败态不变；主线程耗时与并发压测在 E5/R-2 补证据；`save_progress`/会话读写仍在 UI 线程（轻量 SQLite）不改 |
| K6 | 挑战只做三分类、失败归类与可读文案，不做 L1/L2/L3 回注 | `TlsHandshakeReset` 归 `Challenge` 不重试；`RateLimited` 可退避；`SourceErrorKind` 新增 `Challenge`/`RateLimited` 两类文案常量，不改页面布局 |

---

## 2. 目标与验收标准（1.0 切片）

| 编号 | 目标 | 验收方式 | 阶段 |
|---|---|---|---|
| G0 | **1.0 功能范围不变**：VS-01～VS-21 与 `XY-SPEC-004` 现有验收全部通过，不新增页面/功能/数据表 | 既有测试与 `ui_gate` 全绿；测试数只增不减；无 `0012+` 迁移 | E0–E6 |
| G1 | **书源行为等价**：搜索/发现/详情/目录/正文/换源在 200 源夹具与 R-1 验收集上与旧引擎一致 | S-3 差分报告（无未解释差异）+ R-1 全链路 Native 通过 | E2、E5 |
| G2 | **UI 主线程不阻塞**：`XY-IMPL-031`/`XY-IMPL-032` 的异步边界接入新引擎后不退化；Reader 打开/切章/重试/换源后打开仍由后台任务执行 | 既有切片/宿主测试不降 + 主线程耗时/并发压测实测记录（E5、R-2） | E5 |
| G3 | **性能不劣于旧引擎**：20 源并发搜索、含 JS/ajax 源、单页抽取、JS 单次调用、Context 创建有基线且不劣化 | S-7 子集基线（写入 013 §6 对应行） | E4、E5 |
| G4 | **结构可交付**：新 crate 单向依赖、无平台判断泄漏、新 crate 不依赖旧 `xy-*`、旧边只存在于 Host/Platform 过渡 | `tools/engine_gate.py`（E1 新建）+ `cargo tree` | E1–E5 |
| G5 | **可回退**：任一阶段可退回旧引擎（不需要回滚 DB/UI） | E5 回退演练记录：`EngineBackend=Legacy` 启动并通过 R-1 冒烟 | E5 |
| G6 | **1.0 可发布**：`XY-PLAN-009` R-1～R-7 全部有结论 + G0 Go/No-Go 有记录 | 1.0 发布准入报告 | E6 |

---

## 3. 范围切分

### 3.1 目标架构项 × 1.0 前 / 1.0 后（对照 `XY-PLAN-013 §4.2`、`§10.1`）

| 013 目标项 | 1.0 前（本计划） | 1.0 后（013 M5 及以后） | 说明 |
|---|---|---|---|
| `xy-reader-model` | **做**：从 `xy-reader-core` 拆出模型/错误/ports；`core` 保留用例并 re-export，旧 `xy-domain` 不动 | 随 `xy-reader-app` 合并收口 | E1 规范、E2 前完成拆分（供 rule/js/net/source 依赖） |
| `xy-reader-rule` | **做**：新写 IR + 执行器（E2） | 差分达标后继续维护；旧 `xy-rule` 随 M5 删除 | 旧 `xy-rule` 在 1.0 前仍供 `source_bridge`（词典）使用 |
| `xy-reader-js` | **做**：旧 `xy-js` 宿主迁入 + 线程池 + `rquickjs 0.13`（E3） | 旧 `xy-js` 随 M5 删除 | 宿主语义不改（9.1k 行迁移） |
| `xy-reader-net` | **做**：异步 `reqwest`+`tokio`+`rustls`+`http2`+`brotli`、内存 CookieStore、挑战三分类（E4） | `wreq` L1、L2 WebView、L3 solver 1.0 后（S-5b、S-6） | 不改任何 DB 列 |
| `xy-reader-source` | **做**：`CompiledSource` 缓存、五段 pipeline、调度器、CPU 池、健康度、失败归一化、流式合批（E5） | 存储收拢后的合批事务优化在 M5 | 写库经现有 `CacheStore`/`SourceCache` 端口，不建新 store |
| `xy-reader-store` | **不做**：继续 `xy-reader-data` + `platform/database` | M5 迁移 `xy-reader-data` + `database/backup/diagnostics` | 备份、恢复、诊断保持现状 |
| `xy-reader-text/local/render` | **不做**：继续旧 `xy-text`/`xy-local`/`xy-render` | M5 迁移改名 | 排版、本地书、翻页零改动 |
| `xy-reader-platform` 改造 | **不做**：保留系统能力与 `source_bridge/`（过渡回退 + 词典/订阅） | M5 删 `source_bridge/`、加 `browser/` 与 `lifecycle.rs` | 不建 `browser/`、不引 WebView 依赖 |
| `xy-reader-app`（`feature+host` 合并） | **不做**：保留 `xy-reader-feature`、`xy-reader-host` | M5 合并 | 1.0 前不改名、不合并 |
| `apps/reader-desktop`、`apps/reader-android`、`apps/xy-doctor` | **不做**：`apps/reader-slice` 仍是唯一 UI 壳 | M5 / `XY-PLAN-010` | 不新建 app、不改壳目录 |

### 3.2 功能域 × 1.0 前 / 1.0 后

| 功能域 | 1.0 前替换到新引擎 | 1.0 前处理 | 1.0 后 |
|---|---|---|---|
| 搜索（多源）、发现（分类/书单）、详情、目录、正文、换源 | **是** | 新 rule/js/net/source；经 Host 适配器接入现有 `BookDiscoveryPort`/`ChapterSourceAdapter`；流式结果合批写缓存 | — |
| 书源导入/编辑/启停/分组（含 Legado JSON 兼容） | 否（模型与存储不变） | 仅保证新引擎读取同一 `BookSource` 模型；回归导入→搜索→阅读 | M5 后仅结构迁移 |
| 在线原始缓存（raw cache）与清理 | 是（仅走现有端口） | `SourceCache`/`CacheStore` 端口不变；raw cache 不被净化改写 | store 收拢在 M5 |
| 词典查词（真实规则） | 否 | 保持 `platform::source_bridge::RealDictionaryExecutor`（旧 `xy-rule`+`xy-js`），只做回归 | M5 后引擎化（P-10 增强另行） |
| 订阅 RSS/Atom 抓取 | 否 | 保持 `platform::source_bridge::RealFeedFetch`（旧 `xy-net::parse_feed`），只做回归 | M5 后（P-05 增强另行） |
| 本地书、排版、翻页、阅读统计、书签、外观、规则管理、备份/恢复/诊断 | 否 | 零改动回归（`XY-SPEC-004`/R-4） | 备份扩展见 P-12 |
| 语音/TTS、WebDAV、AI、笔记、首页个性化、系统分享 | 不在 1.0 范围 | 不实现 | `XY-PLAN-012` P-06、P-04、P-07、P-09、P-08、P-11 |
| 登录态与凭证安全存储 | 不在 1.0 范围 | 不开放；新 net 只做内存会话 CookieJar（按源 `enabledCookieJar`，不落盘） | P-01 |

### 3.3 明确不做清单（1.0 切片非目标）

- 013 M5 全部内容：`xy-reader-store/text/local/render` 迁移、`platform/browser/lifecycle`、`xy-reader-app` 合并、`apps/*` 改名、`apps/xy-doctor`；
- 013 §5.4 的 L1 桌面 TLS 指纹档（`wreq 0.16.5`）、L2 平台 WebView 回注、L3 外部 solver；S-5b、S-6；
- `concurrentRate` 的数据库类型定论与迁移；`xy-reader-source` 的 SQLite 合批事务优化（M5 store 收拢后）；
- IR 持久化、内容寻址 Blob、`zstd`/DoH/Happy Eyeballs、`catch_unwind` 隔离与 `panic=abort` 评估、插件机制；
- `XY-PLAN-012` P-01～P-12 全部（含 P-06 TTS/朗读、P-04 WebDAV、P-12 备份/诊断扩展、P-10 词典体验、P-05 订阅增强）；
- MD3 开发文档中但不属 1.0 承诺的扩展：登录 UI/`loginUrl`/`loginCheckJs`、WebView/`sourceRegex`/`webJs`、TTS/字典/TXT 目录、`homepageModules`/`relatedBooks`、字体解析、图片解密、`themeAware`、`bookInfoInit`、`purchaseAction`；词典与订阅维持旧 `source_bridge` 实现，不做 1.0 引擎化；
- 旧 `apps/android` 改造、Android 新基线立项（`XY-PLAN-010`）；
- 任何 `apps/reader-slice/ui/**` 改动、任何 `XY-ARCH-008`/`XY-DESIGN-005/006` 视觉或交互改动、任何新 Route/Overlay、任何 `0012+` 数据库迁移。

---

## 4. 现状接线与切换点

### 4.1 现状（2026-12-25）

```text
apps/reader-slice（Slint UI + bindings + AsyncTasks，UI 异步化已完成两增量）
        ▼
xy-reader-host（bootstrap：HostChapterSourceRouter / CompositeBookDiscovery / CompositeDictionaryExecutor / CompositeFeedFetch）
        ▼
xy-reader-platform::source_bridge（LegacySourceDiscovery / LegacyChapterSource / RealDictionaryExecutor / RealFeedFetch）
        ▼
旧 xy-source → xy-rule / xy-js / xy-net（+ 旧 xy-domain）
```

- `source_bridge/mod.rs` 内 `production_engine()` 安装 `xy-js` 钩子并注入 `QuickJsEvaluator`（每任务隔离 Runtime、3s/64MB）；`RealDictionaryExecutor` 依赖旧 `xy-rule`，`RealFeedFetch` 依赖旧 `xy-net`。
- UI 在线接口异步化已完成两个增量：`XY-IMPL-031`（搜索/详情/目录/词典/订阅/首页/换源）与 `XY-IMPL-032`（Reader 打开/指定章节打开/上一章/下一章/目录与书签跳转/当前章重试/换源后打开）；`AsyncTasks` 为 4 固定工作线程、作业/结果队列各 256、16ms 轮询、`RequestGenerations` 9 个代次槽（含 `reader_load`）；`save_progress` 与会话读写仍在 UI 线程（轻量 SQLite）。

### 4.2 1.0 切片完成后的接线（E5 退出）

```text
apps/reader-slice（UI .slint 文件零改动；AsyncTasks 契约不变；`XY-IMPL-031/032` 两增量已接入）
        ▼
xy-reader-host
  ├─ EngineBackend::Native：NativeBookDiscovery / NativeChapterSource → xy-reader-source
  │       → xy-reader-rule / xy-reader-js / xy-reader-net → xy-reader-model
  └─ EngineBackend::Legacy（回退开关，默认仅在 E5 前 / No-Go 时）：platform::source_bridge → 旧引擎
  ├─ 词典：CompositeDictionaryExecutor → platform::source_bridge::RealDictionaryExecutor（现状不动）
  └─ 订阅：CompositeFeedFetch → platform::source_bridge::RealFeedFetch（现状不动）
```

- 新 crate 只依赖 `xy-reader-model`（`source` 另依赖 `rule`，JS/Net 经端口注入；E5 实际依赖以 `XY-ENG-002 v1.1（E5 依赖复核）` 为准）；**新 crate 不依赖任何旧 `xy-*`**；过渡适配器（例如 E3 阶段 `HttpFetcher` 暂由旧 `xy-net` 承载）只放在 `xy-reader-host` 装配层，随 E4 切到 `xy-reader-net` 后移除。
- `EngineBackend` 是 `xy-reader-host` 的内部构造参数（开发/回退/测试用），不暴露为用户 UI 开关；1.0 发布候选默认 `Native`。

---

## 5. 实施阶段（每步：动作 → 核查 → 退出 → 回退）

> 统一验收命令与基线见 §10；阶段实施记录写入 `docs/engineering/`（每阶段一份 `XY-IMPL-` 记录，测试/基准/差分/回退演练证据放 `docs/test/evidence/engine-slice/`）。

### E0 启动决策与范围冻结（不碰代码）

- **对应**：013 §11.1 第 2 条（用户明确确认启动）。
- **动作**：用户确认启动 1.0 切片；冻结 1.0 功能范围（`XY-SPEC-004` + VS-21，不新增）；确认 §7 的 G0 判据与 No-Go 预案；启动 `XY-PLAN-009` R-1 验收集（与 E1 共用）。
- **核查**：
  - [x] 用户明确确认启动（2026-12-25 用户确认“启动”，结论记入 §12 启动记录）；
  - [x] 1.0 冻结范围清单与本计划 §3 一致（2026-12-25 核对：`XY-SPEC-004` + VS-21 现状，无新增功能/页面/表）；
  - [x] G0 判据、No-Go 预案写入 1.0 发布准入检查单（已写入 `XY-PLAN-009` R-7 / §4 / §5，与 §7 一致）；
  - [x] 文档一致：`XY-PLAN-014`/`XY-PLAN-013 §11.1`/`XY-PLAN-009`/总索引/README 五处口径一致（2026-12-25 同步）。
- **退出**：以上四项全部勾选；无代码改动。
- **回退**：仅文档状态行。

### E1 规范闸门 + 夹具/基准/门禁（对应 013 M0 + §12.2 关闭；不改生产代码）

- **动作**：
  1. **文档与 ADR**（逐条见 §6）：新建 `XY-ADR-0012`（新引擎立项 + 1.0 前切片白名单 + 取代 `XY-PLAN-011` + 归档说明）与 `XY-ADR-0013`（JS 线程/Runtime/Context 模型）；修订 `XY-ARCH-007`（升 v1.3：1.0 前允许新增 5 个引擎 crate，其余结构不动；完整 11 crate 重写留 1.0 后 v2.0）、`XY-ARCH-010`、`XY-ARCH-011`、`XY-ENG-001/002`、`XY-SPEC-003`（v1.5）、`XY-SPEC-005`、`XY-COMPAT-001`（v0.5）；`XY-ADR-0008` 加注；`XY-PLAN-011` 标为归档；`XY-SPEC-006/007` 加注"1.0 不改 schema，`concurrent_rate` 类型 1.0 后定论"。
  2. **夹具与基准**：固化 200 条书源夹具（从 `corpus/private/unique.json` 抽样，覆盖 JS/ajax/边界/编码/伪类/无 JS 子集；随机种子、筛选口径、脱敏说明写入夹具 README）；`criterion` 基准骨架（规则编译复用、1MB 单页解析抽取、JS 单次调用、Context 创建、20 源本地回环并发搜索、含 ajax 源）；基准脚本 Linux 可跑、输出格式统一（JSON/Markdown 二选一写死）。
  3. **门禁**：新建 `tools/engine_gate.py`：检查 ① 新 crate 不依赖旧 `xy-*`；② 新 crate 无 `cfg(target_os)`；③ `workspace.members` 白名单（仅允许新增 §3.1 的 5 个 crate）；④ 新 crate 新文件 ≤400 行、禁 `utils.rs/helpers.rs/common.rs/misc.rs`；⑤ 旧引擎依赖边仅限 `xy-reader-platform`/`xy-reader-host` 过渡；接入 CI（与 `XY-PLAN-009` R-5 同批，存量基线 + 新增违规即失败）。
  4. **Spike**：S-1（`rquickjs 0.9→0.13`）与 S-2（Context 成本/线程模型/`java.ajax`）在本阶段出结论；S-3 只做夹具与差分 harness 就绪（结论在 E2 退出）；S-5a（`reqwest` 异步 H2+br 默认栈）在 E4 前完成；S-4 在 E2 内完成。
- **核查**：
  - [x] 冲1–冲7 七条全部关闭（文档新版本与节见 §6 表，逐条有落地文本）；
  - [x] 张1、张3、张4、缺2、缺4 已处理；张2、缺1、缺3、名1–名4 有明确后置时点（见 §6，不阻塞 E2）；缺5 的实现部分已由 `XY-IMPL-032` 完成，E5 只做引擎接入验证（见 §6）；
  - [x] `XY-ADR-0012`、`XY-ADR-0013` 第一版落库并在 `XY-ADR-0000` 索引登记；
  - [x] `XY-PLAN-011` 状态标为"被 XY-PLAN-013/014 取代·归档（历史保留）"，索引与 README 同步；
  - [x] `XY-ARCH-007` 与 `XY-ENG-002` 的行数阈值写为同一句：新引擎 5 crate 新文件 ≤400 行（门禁）；存量五 crate 维持 300 宜拆 / 600 评审（棘轮）；
  - [x] `XY-ENG-002` allowlist 列入 `tokio`、`rquickjs 0.13`、`reqwest`（`http2`/`brotli`）、`fancy_regex`（若 S-4/S-3 采用），每项带用途与复审/到期条件；
  - [x] 200 条夹具提交（受控/脱敏口径清晰）、基准脚本跑通并产出旧引擎基线（写入 013 §6 对应行）；
  - [x] `tools/engine_gate.py` 在基线通过并接入 CI；`tools/ui_gate.py` 通过（`app.slint=686`）；
  - [x] S-1、S-2 有报告（`docs/plan/spike-reports/`）且结论支持；若与 013 冲突，先按 D4 修订 013 再继续；
  - [x] 基线测试未退化：根 workspace 310、切片 18、两个 workspace `cargo fmt --check` 通过。
- **退出**：以上全部勾选（✅ 2026-12-25 全部 `[x]`）+ 用户确认进入 E2（✅ 2026-12-25 用户已确认启动 E2；E1 实施记录见 `XY-IMPL-033`）。
- **回退**：纯文档/夹具/脚本；无生产影响。

### E2 `xy-reader-rule`（对应 013 M1）

- **动作**：新增 `crates/xy-reader-rule`（`ir/` + `exec/`，目录按 013 §4.4）；先完成 `xy-reader-model` 的拆分（模型/错误/ports 移出，`xy-reader-core` re-export 保持旧路径可用）；实现词法器（引号/括号/注释/JS 感知）→ IR → 校验/诊断（Span）→ 执行器（伪类 lowering、XPath 子集、JSONPath、模板、替换、正则三档）；两级 LRU（规则/源）+ 版本键；`JsEvaluator` 端口先经 Host 适配旧 `xy-js` 跑差分；**不接入 Host 生产路径**。实现口径以 `XY-SPEC-005 v0.2（校订 1）` 为准：**`@@` 仅作为 `{{}}` 模板默认规则标志头（不是顶层分隔符/连接符），`%%` 为交替取值 `Interleave`（不得映射 `Alt`/`Concat`）**；补齐模板上下文、`@js:` 仅尾部/`<js>` 任意位置、连接符同种且不含 JS/正则、`@put/@get` 与 `java.put/get` 边界校验。
- **核查**：
  - [x] `xy-reader-model` 拆分后 `xy-reader-core` 原有用例/端口路径不破坏，172→不降；
  - [x] S-3 差分：200 源主链路（搜索/发现/详情/目录/正文）与旧 `xy-rule` 一致，差异按 `XY-SPEC-005 §4.1` 四分类逐条归因（`legacy_bug`/`unsupported_1_0`/`md3_only_deferred`/`implementation_gap`），无未解释差异；
  - [x] 边界用例全覆盖：333 类 `@js:` 后含 `##`/`||`、引号/括号/注释、`<js>`、`{{}}`（含 URL 仅 JS 与 `@@` 标志）、`%%` 交替、连接符同种限制、`@xpath:`/伪类、正则三档，各有单测；**不得把 `@@` 当分隔符或把 `%%` 当 `Alt`/`Concat`**；
  - [x] S-4 结论落 `docs/plan/spike-reports/` 并回填 `XY-SPEC-005 §3.4`；XPath 维持 D2 简化子集或按 S-4 结论更新 013（D4），未支持轴/函数编译期诊断；
  - [x] 编译期诊断可定位到字段/规则片段/位置；未知字段不报错，已知 1.0 不支持字段/选项（`webView`/`webJs`/`sourceRegex`/`themeAware`/`bookInfoInit` 等）按规格给 `Unsupported` 诊断；
  - [x] LRU 有界/失效/版本键变化重编译有测试；
  - [x] 基准：规则编译复用、单页抽取不劣于旧实现（数据写入 013 §6）；
  - [x] 结构：`xy-reader-rule` 只依赖 `xy-reader-model`；无万能文件；新文件 ≤400 行；`engine_gate.py` 通过；
  - [x] 回归：根 workspace 测试全部通过（数量 ≥310（含 `XY-IMPL-032` 新增 Host 1 项））、切片 ≥18、`ui_gate` 通过；`apps/reader-slice/ui` 无 diff。
- **退出**：差分与基准达标、S-4 结论记录、用户确认（✅ 前三项 2026-12-25 完成，见 `XY-IMPL-034`；**待用户确认进入 E3**）；旧 `xy-rule` 仍保留。
- **回退**：新 crate 不在生产路径，直接停用；旧引擎不受影响。

### E3 `xy-reader-js`（对应 013 M2）

- **动作**：`crates/xy-js` 宿主（约 9122 行）迁入 `crates/xy-reader-js` 并按域拆分（prelude 原样迁移、语义不变；旧 `xy-js` 保留回退）；实现 JS 专用 OS 线程池（默认 4，可配 4–6；实现 clamp 1–6，1 仅测试/降档）、每线程独占 1 个 `Runtime`、每 job 新 Context（D3，按 S-2 留开关）；`rquickjs` 按 S-1 升 0.13；`java.ajax` 走 JS 线程内 current-thread tokio runtime + `HttpFetcher`/`CookieStore` 端口（E3 期间由 Host 注入旧 `xy-net` 适配，E4 后换 `xy-reader-net`）；`put/get` 改 host 侧 job 作用域；`RuleBridge` 端口接 `xy-reader-rule`；资源 64MB/3s、超限丢线程重建；`Packages`/`importClass` 保留。
- **核查**：
  - [x] 宿主 API 覆盖按 `scan.json` TOP API 与 `docs/compat/api-list.json` 逐项对照，缺口列表化（只允许已登记的 C 档不实现项）：`E3-JS-API-对照表.md` 92 项，支持 77 / 登记后置不支持 15（A 5 + B 3 + C 7，与 `XY-COMPAT-001 v0.5 §11.1/§11.2` 快照一致），无未解释缺口；
  - [x] `Packages`/`importClass` 用例通过；`java.ajax` 401 源样本行为与旧实现一致（本地回环）：`packages_and_import_class_use_minimal_bridge`、`legacy_http_401_keeps_legacy_js_semantics_loopback`；
  - [x] 资源：3s 超时、64MB 上限、无限循环中断、超限线程重建各有测试（`pool_core.rs`）；
  - [x] `java.ajax`：超时取 `min(剩余 JS 预算, 单请求超时)`、可取消、计入请求限流（E3 为唯一 `HttpFetcher::fetch` 出口且单次计数=1；per-host 限流由 E4/E5 承接）、不触发交互验证（Challenge 单次不重试不验证）、与主客户端 Cookie 互通，各有测试；
  - [x] 隔离：并发 + 串行下两个 job 的 `put/get` 与 `globalThis` 不互漏（`runtime_per_worker_context_per_job`、`put_get_isolated_between_concurrent_jobs`）；
  - [x] 压测：4/6 线程下 JS 源与 ajax 源吞吐/延迟、单 Runtime 与并发 RSS，数据回填 013 §6（证据 `docs/test/evidence/engine-slice/e3/`）；
  - [x] 结构：`xy-reader-js` 只依赖 `xy-reader-model`（不依赖旧 `xy-js/net`）；过渡适配在 Host；`engine_gate.py` 通过；
  - [x] 回归：旧 JS 测试全过（6）+ 新线程模型测试全过（14 + Host 7）；根 workspace 367 / 切片 18 / `ui_gate` 通过；`apps/reader-slice/ui` 无 diff。
- **退出**：全部勾选；S-1/S-2 结论回填 013；用户确认（✅ 前三项 2026-12-25 完成，见 `XY-IMPL-035`；E4 已完成，见 `XY-IMPL-036`）；旧 `xy-js` 保留。
- **回退**：旧 `xy-js` 保留，经端口/装配切回。

### E4 `xy-reader-net`（对应 013 M3，不含 wreq/WebView）

- **动作**：异步 `reqwest 0.12`（`rustls` + `http2` + `brotli` + 保留 `gzip`）+ `tokio`；自建内存 `CookieStore` 与 `enabledCookieJar` 按源联动（clearance 只存内存，不落盘、不入备份/诊断）；每 host 连接池；重定向/超时/编码识别；`concurrentRate` 解析函数支持 `N/ms` 与纯毫秒（仅内存对象，不动 DB）；挑战三分类 `HttpStatus(403/429/503) | HtmlMarker | TlsHandshakeReset`；`Challenge` 不自动重试、`RateLimited` 退避重试；`HttpFetcher` 端口实现；**不引入 `wreq`、WebView、外部 solver**。对 MD3 URL options 的 `retry/proxy/type` 按 `XY-SPEC-005 §4.1` 在请求层明确“映射或显式 `Unsupported`”，`<,{{page}}>` 简写纳入模板/请求测试，不静默忽略。
- **核查**：
  - [x] 行为回归：header 注入/合并、重定向、超时、编码、取消，对旧 `xy-net` 对齐（单测 + 本地回环）；
  - [x] URL options：`retry/proxy/type` 映射或 `Unsupported` 有单测；`webView:true` 不生效并给显式诊断；`<,{{page}}>` 分页简写通过；
  - [x] Cookie：`enabledCookieJar` 开/关、跨请求保持、与 JS 客户端共用（Host 装配）有测试；进程退出/重启不落盘，测试断言无敏感文件写入；
  - [x] 限流解析：`3/1000`、`500`、空串三种输入单测；确认 `"3/1000"` 不再静默丢失（注：DB 仍为 INTEGER，读取路径维持现状，1.0 后统一定论）；
  - [x] 挑战识别：403/429/503、HTML 标记、TLS 握手重置（连接 reset）三类测试；`Challenge` 不重试、`RateLimited` 退避；`SourceErrorKind` 两新变体与 `user_message()` 有测试；
  - [x] 代码检查：tokio worker 无阻塞调用、async 上下文无 `block_on`（grep + clippy + 审查）；
  - [x] S-5a：本地回环 H2+br 延迟/吞吐写入 013 §6；确认未引入 `wreq`/WebView/平台浏览器依赖（`engine_gate.py` + `Cargo.toml` 审查）；
  - [x] 结构：`xy-reader-net` 只依赖 `xy-reader-model`；无平台判断；`engine_gate.py` 通过；
  - [x] 回归：根 workspace/切片测试与 `ui_gate` 不降；`apps/reader-slice/ui` 无 diff。
- **退出**：全部勾选；`HttpFetcher` 可替换旧适配器（E3 Host 回归 6 项与新增 Host 装配 2 项通过）；用户确认（✅ 2026-12-25 完成，见 `XY-IMPL-036`；**待用户确认进入 E5**）；旧 `xy-net` 保留。
- **回退**：旧 `xy-net` 保留（词典/订阅仍用其 `parse_feed`，不受影响）。

### E5 `xy-reader-source` + Host 切换 + Reader 异步路径回归与耗时验证（对应 013 M4；不重做 `XY-IMPL-032`）

- **动作**：
  1. **`crates/xy-reader-source`**：`CompiledSource` 缓存（`(IR_FORMAT_VERSION, compiler_version, source_hash)`）、五段 pipeline（search/explore/detail/toc/content）、调度器（优先级 `manual_order`/`weight`/`respond_time_ms`；每源作业数与每 host 请求数分离；许可只包单次 HTTP 请求，不跨等待 JS/子任务持有）、CPU 池（有界，Android 可降档的配置位预留）、`AppScope` 取消作用域、健康度口径（不计 `Cancelled`/离线/退后台）、失败归一化（含 `Challenge`/`RateLimited`）、流式结果 100–200ms 或按源完成合批；缓存写入走现有 `SourceCache`/`CacheStore` 端口（不建新 store、不改 schema）。
  2. **Host 装配切换**：在 `xy-reader-host` 新增 `NativeBookDiscovery`/`NativeChapterSource`（实现现有 `BookDiscoveryPort`/`ChapterSourceAdapter` 等价接口）；`EngineBackend { Legacy, Native }` 作为构造参数；默认先 `Legacy`，按本节第 4 项灰度切到 `Native`；`source_bridge` 原样保留供回退/词典/订阅。
  3. **Reader 异步路径对接（不改 UI 桥）**：`XY-IMPL-032` 已完成 `ReaderFeature::begin_*/finish_*`、`ReaderChapterTask` 与 `open_reading_async`，`AsyncTasks` 契约（4 固定工作线程、作业/结果队列各 256、16ms 轮询、`RequestGenerations` 9 个代次槽含 `reader_load`）保持不动；E5 只做新引擎接入后的回归与测量——打开/指定章打开/上下章/目录与书签跳转/当前章重试/换源后打开全部走新引擎；如发现需改 UI 行为/控件，停下报用户按 `XY-ARCH-008`/`XY-DESIGN-006` 流程另行确认，不在 E5 内改 `ui/`。
  4. **灰度顺序**（每档跑 200 源夹具对应子集 + R-1 验收集，通过才进下一档）：
     ① 静态 HTML 无 JS 源（发现/搜索/详情/目录/正文）→ ② 含 `@js:` 非 ajax 源 → ③ 含 `java.ajax` 源 → ④ 编码/重定向/超时/限流边界源 → ⑤ 多源并发搜索、换源、缓存清理、Reader 全部异步路径 → ⑥ 默认切 `Native`。
- **核查**：
  - [x] 行为回归：搜索/发现/详情/目录/正文结果对旧 `xy-source` 一致（回环 + 夹具 + R-1 全链路：导入→搜索→详情→加书架→更新目录→正文→换源→缓存清理）；
  - [x] 并发/死锁：限额=1 的源 + 规则含 `java.ajax` 不卡死；许可不跨等待持有（审查 + 压测）；取消（`AppScope`/用户/超时）后不写库不刷 UI；
  - [x] 健康度：`Cancelled`/离线/退后台不计失败；`Challenge`/`RateLimited` 计数口径有测试；
  - [x] 合批：20 源搜索流式结果合批写缓存/刷 UI，无逐条抖动（测试记录）；
  - [x] 排序：`manual_order`/`weight`/`respond_time_ms` 生效；
  - [x] 性能：S-7 子集（20 源并发搜索 P50/P95、含 ajax 源、CPU 池饱和、取消响应、内存）写入 013 §6（E1 仅规则评估微基准、无 20 源旧引擎基线，故不作跨引擎数值断言；规则热路径沿用 E1/E2 不劣化结论，真实外网对比后置 R-2）；
  - [x] Host：`Native` 与 `Legacy` 都通过 R-1 冒烟；`EngineBackend=Legacy` 回退演练有记录；用户界面无任何引擎开关；
  - [x] **UI 零改动**：`git diff --name-only -- apps/reader-slice/ui` 为空；`app.slint=686`；`tools/ui_gate.py` 通过；无新增 Route/Overlay；
  - [x] **Reader 异步路径回归**：`XY-IMPL-032` 的 `begin_open`/`begin_open_at`/`begin_jump_in_book`/`begin_retry_current`/`begin_next_chapter`/`begin_previous_chapter`/`finish_chapter_load` 在新引擎下全部通过；`RequestGenerations` 9 个代次槽（含 `reader_load`）独立递增、过期结果丢弃（含快速切章）；加载/失败/重试保留旧章旧进度语义不变；不向工作线程传 `Window`/`Rc<RefCell<_>>`；
  - [x] **主线程耗时/并发证据**：`Native` 与 `Legacy` 下打开/切章/重试/换源后打开的主线程单次调用耗时有实测对比（R-2 口径；不做连接级取消的宣称，除非实测）；`XY-IMPL-032` 中仍在 UI 线程的 `save_progress`/会话读写保持轻量、无长阻塞；
  - [x] `XY-IMPL-031`/`XY-IMPL-032` 衔接注记：E5 实施记录注明"引擎对接未改 UI 桥/未改 `.slint`；连接级取消与压测证据由 R-2 跟踪"（缺5 的实现部分已由 `XY-IMPL-032` 关闭）；
  - [x] 结构：`xy-reader-source` 只依赖 `xy-reader-model/rule`（JS/Net/Cache 经端口注入，dev 依赖 `xy-reader-js` 仅测试；`XY-ENG-002 v1.1（E5 依赖复核）`）；无平台判断/旧 `xy-*` 依赖；`engine_gate.py` 通过；
  - [x] 回归：根 workspace 测试全部通过且数量 ≥310、切片 ≥18、两个 workspace `cargo fmt --check`、`ui_gate` 全过；无 `0012+` 迁移、schema 仍 v11。
- **退出**：全部勾选 + 用户确认（✅ 2026-12-25 完成，见 `XY-IMPL-037`；**待用户确认进入 E6**）；1.0 发布候选默认 `EngineBackend::Native`（已设为默认）；旧引擎不删，留待 1.0 后 M5。
- **回退**：改 `EngineBackend` 回 `Legacy` 重启即可（无数据变更需回滚）；R-1 冒烟通过作为回退完成判据。

### E6 1.0 发布衔接、G0 Go/No-Go 与冻结（与 `XY-PLAN-009` R-7 合并）

- **动作**：按 `XY-PLAN-009` 跑 R-1～R-7（R-1 验收集需在引擎切换前后各跑一次并保留两份结果）；做 VS-16～VS-21 与 `XY-SPEC-004` 回归；形成 1.0 发布准入报告（含 G0 结论）；冻结 1.0 候选；关闭或降级剩余阻塞项；1.0 后待办转 `XY-PLAN-013` M5 与 `XY-PLAN-012`。
- **G0 引擎 Go/No-Go（写入 1.0 发布准入报告）**：

| 维度 | Go（1.0 默认 `Native`） | No-Go（1.0 用 `Legacy` 照常发布） |
|---|---|---|
| 等价性 | S-3 差分无未解释差异；R-1 全链路 `Native` 通过、`Legacy` 冒烟通过 | 任一未解释差异或全链路失败 |
| 性能 | S-7 子集不劣于 E1 旧引擎基线，或劣化在 `XY-ARCH-011` 预算内且用户明确接受 | 超出预算且用户不接受 |
| 稳定性 | 无死锁、无未隔离 panic、无线程/内存泄漏（压测与长跑记录） | 出现死锁/泄漏/未处理崩溃 |
| 数据与安全 | 无 schema 变更；备份恢复/清缓存/删书级联回归通过；Cookie 不落盘；诊断不含正文/Token | 任一数据/隐私回归 |
| 发布阻塞 | 1.0 准入无 P0/P1 未关闭项 | 有未关闭 P0/P1 |
| 文档 | §6 的 1.0 切片相关文档与索引/README 已同步 | 关键文档与实际实现不一致 |

- **No-Go 处理**：`EngineBackend` 默认改回 `Legacy`（或发布分支不启用 `Native`）；新 crate 保留在 workspace 但不在主路径（或按用户决定移出）；1.0 按原 `XY-PLAN-009` 路径发布；延后原因与下一步写入 013/014 变更记录，作为 1.1 或 M5 输入；**不视为计划失败**。
- **核查**：
  - [ ] `XY-PLAN-009` R-1～R-7 结论齐全（或明确引用 009 的记录）；
  - [ ] G0 结论（Go/No-Go）有记录并由用户确认；
  - [ ] `XY-SPEC-004`/VS-16～VS-21 回归通过；`app.slint=686`、`ui_gate` 通过；
  - [ ] 文档同步：`XY-ARCH-005 §4.2/§8.1`、`XY-ARCH-009` 网络/规则/JS 行现状段、`XY-SPEC-003 §2.12` 现状段改为"Native 新引擎 + Legacy 回退"；索引/README 更新到切片完成或 No-Go 状态；
  - [ ] `XY-PLAN-013` §14/§15 追加"1.0 切片实施结果"（若实施完成）；
  - [ ] 1.0 待办清单：M5 项（store/text/local/render、platform browser/lifecycle、app 合并、删 `source_bridge` 与旧四件、apps 改名/xy-doctor）、`XY-PLAN-012` P-01～P-12 已登记。
- **退出**：1.0 发布准入通过 + G0 记录 + 用户确认发布/冻结。
- **回退**：No-Go 路径；发布包默认 Legacy（无需回滚数据/UI）。

---

## 6. 文档与 ADR 闸门清单（1.0 切片口径）

> 冲突编号沿用 `XY-PLAN-013 §12.2`；`阶段` 列决定何时必须完成；**E1 未完成"必须 E1"项前不得写引擎生产代码**。

| 编号 | 目标文档 | 动作（目标版本 / 节） | 阶段 | 当前状态 |
|---|---|---|---|---|
| 冲1 | `XY-ARCH-007` | 升 **v1.3**（1.0 前切片）：§1 改为"保留五 crate + 允许新增 `xy-reader-model/rule/js/net/source` 5 个引擎 crate；1.0 后 M5 再按 013 升 v2.0 收拢 11 crate"；§2 目录树补新 crate 落位；§5 迁移路线指向 `XY-PLAN-014` E1–E5 | E1 | 已完成（2026-12-25） |
| 冲2 | `XY-ARCH-007`、`XY-ENG-002` | 两文写同一阈值：新引擎 5 crate 新文件 **≤400 行（门禁）**；存量五 crate 维持 **300 宜拆 / 600 评审**（棘轮）；删除"≥300 与 ≤400 并存"的歧义表述 | E1 | 已完成（2026-12-25） |
| 冲3 | `XY-ARCH-010 §4.3/§6`、`XY-ARCH-011 §1.1`、`XY-ADR-0013` | 统一为"4–6 个专用 OS 线程（默认 4）、每线程独占 1 Runtime 跨 job 复用、每 job 新建 Context（D3）、超限丢线程重建、64MB/3s"；`XY-ADR-0013` 第一版记录并关闭 ARCH-010 §10 的 JS 选型未决 | E1 | 已完成（2026-12-25） |
| 冲4 | `XY-SPEC-003`、`XY-ARCH-010 §5.1/§5.2` | `XY-SPEC-003` 升 **v1.5**：`SourceErrorKind` 增 `Challenge`/`RateLimited`，同步 `SourceFailure`、`user_message()`、穷举 `match` 与 UI 文案常量；ARCH-010 §5.1 增两行、§5.2 拆分"传输层连接重置→`Network` 可重试"与"TLS 握手重置→`Challenge` 不重试" | E1 文档；E4 代码/文案 | 已完成（2026-12-25） |
| 冲5 | `XY-ARCH-011` | 升 **v1.1**：§1.1 线程表、§1.3 改为"tokio 为 I/O 与调度执行器，CPU/JS 池有界独立；生命周期归 platform 驱动、app 装配"；§6.1 参考值随 D3 | E1 文档；E5 实现验证 | E1 文档已完成（2026-12-25）；E5 实现验证完成（2026-12-25，`XY-IMPL-037`：tokio 调度 + 有界 CpuPool/JS 池/共享阻塞池） |
| 冲6 | `XY-ENG-002` | 升版：重画 §2.1 依赖矩阵（`model` 零内部依赖；`rule/js/net → model`；`source → model+rule`（E5 落地为端口注入 JS/Net，dev 依赖 js；详见 `XY-ENG-002 v1.1（E5 依赖复核）`））；§2.2 allowlist 增 `tokio`、`rquickjs 0.13`、`reqwest http2+brotli`、`fancy_regex`（若用），带用途与到期/复审；旧 `xy-*` 边只降不升，退出条件指向 013 M5 | E1 | 已完成（E1；E5 依赖复核已同步） |
| 冲7 | `XY-ADR-0008`、`XY-SPEC-005`、`XY-ARCH-010 §9.6`、`XY-PLAN-011` | `XY-ADR-0008` 加注"实施时点与范围被 XY-PLAN-013/014 修订"（经 ADR-0012）；`XY-SPEC-005` 标注以 013 §5.1 为准；`XY-ARCH-010 §9.6` 指向 E2；`XY-PLAN-011` 标归档（顶部状态 + 索引行） | E1 | 已完成（2026-12-25） |
| 张1 | `XY-ARCH-010 §9/§10` | §9 改写为"阶段 1 端口适配（`XY-PLAN-008`，已完成）→ 阶段 2 按 013 的 M1–M5（1.0 前只做 014 E1–E5）"；§10 两项未决标"由 ADR-0012/0013 关闭" | E1 | 已完成（2026-12-25） |
| 张3 | `XY-ARCH-009`、`XY-ARCH-011 §8`、`XY-ARCH-010 §7` | 加注："按源会话 CookieJar 仅内存、不落盘、不入备份/诊断；登录态凭证仍归 P-01 平台安全存储，1.0 不开放" | E1 | 已完成（2026-12-25） |
| 张4 | `XY-SPEC-005` | 升版对齐 013 §5.1（节点、词法器、正则三档、LRU 版本键、1.0 不持久化 IR）；`Put/Get` 存活域写死为 host 侧 job 作用域、每 job 清空；运行期只保留 Host 级 `EngineBackend` 整体切换，不做单请求双引擎自动回退，影子对照只在夹具/离线进行 | E1 | 已完成（2026-12-25） |
| 缺2 | `XY-COMPAT-001` | 升 **v0.5**：脚注三套口径（整源任意 `java.*`=1229/27.57%；规则字段含 JS=1875/42.1%；C2 需 JS 非 WebView=1892/42.44%）；补 L1/L2/L3 覆盖矩阵（L1/L2/L3 标"1.0 后"）、边界用例集、Rhino 范围；C 档 `java.webView*` 不属 1.0 | E1 | 已完成（2026-12-25） |
| 缺4 | `XY-ENG-001` | 增条：引擎 crate 用 `xy-reader-<capability>` 小写连字符、模块 `snake_case`、目录按 013 §4.4 | E1 | 已完成（2026-12-25） |
| 缺5 | `XY-IMPL-032`（已落库）、E5 实施记录 | 实现已由 `XY-IMPL-032` 完成（Reader 打开/指定章节打开/上下章/目录与书签跳转/当前章重试/换源后打开迁出主线程；`RequestGenerations` 9 个代次槽含 `reader_load`；`AsyncTasks` 4 线程/队列 256/16ms 不变）；E5 只需在接入新引擎后回归这些边界并加一条"引擎对接未改 UI 桥；连接级取消/压测证据由 R-2 跟踪"的衔接注记 | E5（仅验证与注记） | 实现已完成（`XY-IMPL-032`）；引擎对接验证完成（2026-12-25，`XY-IMPL-037`） |
| 张2 | `XY-ARCH-010 §1.2`、`XY-ARCH-011 §8`、`XY-COMPAT-001 §3.6`、`XY-ADR-0014` | WebView 挑战回注只做 L2、仅按源 clearance、不做登录态/验证码；`XY-ADR-0014` 记录 L1/L2/L3 通道 | 1.0 后 | 后置 |
| 缺1 | `XY-ARCH-009` | 升 v1.1：补"挑战回注（L2）""TLS 指纹档（L1，仅桌面）"两行（1.0 后）；E6 先更新网络/规则/JS 行现状为"Native + Legacy 回退"、测试快照、"Feature 状态→app 状态" | E6（现状段）/1.0 后（新行） | 部分后置 |
| 缺3 | `XY-SPEC-006/007` | E1 加注"1.0 不改 schema，`book_sources.concurrent_rate` 保持 INTEGER；类型定论与 `subscriptions` TEXT 差异留 1.0 后 M5 前"；定论在 1.0 后 | E1 注记已完成 / 1.0 后定论 | 注记已完成（2026-12-25）；定论待 1.0 后 |
| 名1/名2/名3/名4 | `XY-ARCH-008`、`XY-DESIGN-005/006`、`XY-ARCH-005 §8.1`、`XY-ADR-0011/0010`、`XY-SPEC-003 §2.12` | 名称与"Feature/Host→app"等称呼随 M5 一次替换（013 §12.2 名1–名4）；名3 的现状段 E6 先小改（见上） | 1.0 后（名3 现状段 E6） | 后置 |
| 关联 | `XY-ADR-0012` | 新建：新引擎立项；1.0 前只做 014 的 E1–E5；部分取代 `XY-ADR-0010/0011` 的 crate 名称清单（待 M5 生效）；取代 `XY-PLAN-011` 规则引擎范围；`XY-PLAN-011` 归档 | E1 | 已新建（v1.0，2026-12-25） |
| 关联 | `XY-ADR-0013` | 新建：JS 运行时模型（每线程 1 Runtime、每 job 新 Context、默认 4 线程、超限重建） | E1 | 已新建（v1.0，2026-12-25） |
| 关联 | `XY-PLAN-009` | 增补 1：非目标/前置条件/R-1/R-5/R-7 与 014 衔接（允许 1.0 前引擎切片，设 G0） | 本文落库时 | 已完成（见 009 顶部） |
| 关联 | `00-项目文档总索引.md`、`README.md` | 登记 XY-PLAN-014，同步 013 补充 2、009 增补 1 | 本文落库时 | 已完成（§11） |

---

## 7. 与 `XY-PLAN-009`（1.0 发布收口）的衔接

| 009 任务 | 与 1.0 切片的关系 | 执行要求 |
|---|---|---|
| R-1 真实书源验收集 | **共用**：既是 009 验收集，也是 E5 切换前后对照集 | E0 启动；E1 与 200 源夹具对齐；E5 切换前后各跑一次；E6 复跑留证 |
| R-2 稳定性与性能 | Reader 在线路径异步化已由 `XY-IMPL-031/032` 完成（`Native` 接入后需回归）；S-7 子集为基线；连接级取消与主线程耗时/并发压测证据留 R-2 | E5 记录 `Native` 下的主线程耗时/并发对比；E6 与 009 R-2 汇总 |
| R-3 安全与隐私 | 新 net 的内存 CookieJar、`SourceFailure` 脱敏、`user_message()` 不暴露片段/规则/请求 | E4 单测 + 审查；E6 汇总 |
| R-4 数据升级与恢复 | 1.0 切片不改 schema、不动备份实现；只做回归 | E5 确认无迁移；E6 跑备份恢复/清缓存/删书级联回归 |
| R-5 架构门禁与 CI | E1 的 `tools/engine_gate.py` 与 009 R-5 同批；`XY-ENG-002` 新 allowlist 一致 | E1 接入；E6 确认新增违规为 0 |
| R-6 发布工程与合规 | 新依赖许可（`tokio` MIT、`rquickjs` MIT、`reqwest` MIT/Apache-2.0、`fancy_regex` MIT/Apache-2.0 等，实施时以实际 crate 为准）写入 `NOTICE`；`wreq` 不进 1.0，无需声明 | E6 |
| R-7 功能验收与发布准入 | 加入 G0 引擎 Go/No-Go 结论与证据引用；其余按 009 原口径 | E6 |

- **1.0 功能范围冻结**：沿用 `XY-SPEC-004` + VS-21 现状，不因切片新增任何页面/功能/表；切片只替换后台引擎实现。
- **不绑定**：1.0 是否携带 `Native` 由 G0 决定；No-Go 时 009 的 R-1～R-7 照常进行（用 `Legacy`）。

---

## 8. 风险、回退与止损

| 风险 | 影响 | 处理 |
|---|---|---|
| 引擎重写导致 1.0 延期 | 发布推迟 | E0 即确认 G0/No-Go 预案；E6 判 No-Go 时 1.0 用旧引擎发布；切片进度不阻塞 009 其它 R 项 |
| S-3 差分出现大量未解释差异 | E2 无法退出 | 差异逐条归因（旧 bug/不支持）；旧 `xy-rule` 保留；E2 不进入下一阶段；必要时按 013 D4 修订方案 |
| 新引擎引入新依赖/平台判断 | 架构漂移 | E1 的 `engine_gate.py` 新增违规即失败；ENG-002 allowlist 带到期/复审；platform 之外禁 `cfg(target_os)` |
| 新引擎同步/阻塞代码进入 Reader 异步任务导致卡顿或主线程等待 | 阅读卡顿/违反 R-2 | E5 回归 `XY-IMPL-032` 的 `begin_*/finish_*` 边界并对 `Native`/`Legacy` 做主线程耗时对比（K5）；未达标不设默认 `Native` |
| 双引擎并存导致行为漂移 | 维护混乱 | E1 规定默认路由只走一个引擎；`Legacy` 仅回退与词典/订阅；E6 后 1.0 后待办明确 M5 删除时点；不新增第二套中间层 |
| 用户数据受损 | 丢失进度/书源/备份 | 1.0 切片无 schema 迁移、不改 `store`；E5 断言 schema v11 与用户表未动；回退不需回滚数据 |
| 误把 1.0 后能力提前做（TTS/备份/WebView/登录） | 范围膨胀 | §3.3 明文排除；审查时以"是否在 §3.1/§3.2 的'是'列"为唯一准入 |

---

## 9. 与 `XY-PLAN-013` 的口径差异（已同步进 013 §11.1）

| 项 | 013 原文口径 | 1.0 前切片（本计划） | 1.0 后 |
|---|---|---|---|
| 迁移范围 | M0–M5 五步全量 | 只执行 M0 + M1–M4 的子集（= 014 E1–E5） | M5 及 013 §13.3 Follow-up |
| 替换即删旧 | 每个替代 crate 验收后即移出 members | **1.0 前不移出**：旧四件保留供回退与词典/订阅；`source_bridge` 保留 | 1.0 后 M5 删除并归档 |
| Spike 门槛 | S-1～S-7 全须结论 | 必须：S-1、S-2（E1）、S-3（E2）、S-4（E2）、S-5a（E4）、S-7 子集（E5）；**后置**：S-5b（`wreq`）、S-6（WebView） | S-5b/S-6 与完整 S-7 |
| 文档修订范围 | `XY-ARCH-007` 直接升 v2.0 重写 11 crate | 先升 v1.3：仅白名单 5 个引擎 crate；`XY-ARCH-008`/`XY-DESIGN-005/006` 名称同步仍留 M5 | v2.0 全量 |
| `concurrentRate` | M3 前定论 DB 类型 | 1.0 不改 schema（K3）；只做解析函数与单测；E1 在 SPEC-006/007 加注 | M5 前定论 |
| 启动条件 | §11 四条 | 按 E0（确认启动）+ E1（冲类与 013 所指的其余文档闸门、S-1/S-2、夹具/基准/门禁）落地；第 3 条"冲类全部关闭"不变 | 同 013 原门槛 |

- 除上述差异外，D1–D4、目标 crate 职责/依赖方向、JS/网络/调度/存储/失败语义、`§12.2` 的 合 类结论全部沿用 013；若本计划与 013 冲突，以 013 为准并回改本文。

---

## 10. 统一验收命令与各阶段门禁

| 闸门 | 命令 / 方法 | 基线期望 | 何时执行 |
|---|---|---|---|
| 根 workspace 测试 | `cargo test --workspace` | 2026-12-25 当前 402 passed（E4 后；E2 基线 346、E3 367），阶段推进只增不减 | E1–E6 每阶段退出前 |
| 切片测试 | `cd apps/reader-slice && cargo test` | 基线 18 passed，只增不减 | E1–E6 每阶段退出前 |
| 切片构建 | `cd apps/reader-slice && cargo build` | 零告警 | E1–E6 每阶段退出前 |
| 格式化 | 根 workspace 与 `apps/reader-slice`：`cargo fmt --check` | 通过 | E1–E6 每阶段退出前 |
| UI 门禁 | `python3 tools/ui_gate.py` | 通过；`app.slint=686`（上限 760） | E1–E6 每阶段退出前 |
| 引擎门禁 | `python3 tools/engine_gate.py`（E1 新建） | 新增违规为 0；旧边只在白名单 | E1 起每阶段退出前 |
| UI 零改动 | `git diff --name-only -- apps/reader-slice/ui` | 必须为空（除 E5 不改 ui 的原则外无例外） | E2–E5 每阶段退出前 |
| DB 零改动 | 检查 `crates/*/src/database/migrations/` 无 `0012+` 文件；schema 版本断言 | 仍 v11 | E2–E6 |
| 差分/基准 | S-3 差分报告、bench 输出 | 无未解释差异；不劣于旧引擎基线 | E2、E4、E5 |

---

## 11. 本文落库核查记录（2026-12-25）

| # | 核查项 | 方法 | 结果 |
|---|---|---|---|
| 1 | 基线事实：五 crate 172（32/16/30/10/84）、根 310、切片 18、`app.slint=686`（上限 760）、members=18、旧四件 15452 行 | 与 `00-项目文档总索引` 快照（v4.47）、`XY-PLAN-013 §3.2`、`XY-IMPL-032` 交叉核对 | 一致（已同步 `XY-IMPL-032`：Reader 异步化后 172/310/18、`RequestGenerations` 9 槽） |
| 2 | 与 013 的口径一致性：D1–D4、crate 依赖方向、K2 对"替换即删旧"的时点例外、S-1～S-7 拆分、K3 不改 schema | 逐条对照 013 §1.1/§4.1–§4.3/§9/§10.2/§12.2，并在 013 §11.1 写入对应口径 | 一致（差异已在 §9 显式登记） |
| 3 | 与 009 的衔接：R-1～R-7 职责不重叠、不冲突；G0 Go/No-Go 与 No-Go 预案写入 009 | 对照 009 §1 非目标/§2 前置/§3 任务表/§5 风险，并修订 009 顶部、状态、直接约束、§1 非目标、§2、§3 R-1/R-5/R-7、§4 并行与 G0、§5 风险、§6 复核、§7 变更记录 | 一致（009 已升"增补 1"） |
| 4 | 与 UI 约束一致：不触碰 `XY-ARCH-008`/`XY-DESIGN-005/006`、`apps/reader-slice/ui/**` 零改动；Reader 异步路径沿用 `XY-IMPL-032`，E5 只回归验证 | 对照 `XY-ARCH-008` 固定原则 1–8 与 `XY-DESIGN-006` 现状边界、`XY-IMPL-032` 契约；本文 K4/K5 与 E5 核查项显式约束 | 一致（无 UI 侧改动；不做第二切片，仅验证 `begin_*`/`finish_*`、`open_reading_async`、9 槽与主线程耗时） |
| 5 | 文档闸门覆盖：013 §12.2 的 冲1–冲7、张1/张3/张4、缺2/缺4 在 §6 全部有 E1 行；张2、缺1、缺3、缺5、名1–名4 有明确后置时点 | 逐条对照 §12.2 判定表（24 条） | 一致（E1 必须 12 条；后续 E2–E5 3 条；1.0 后 7 条；合 4 条无需改；缺5 已由 `XY-IMPL-032` 完成，E5 仅验证） |
| 6 | 引用路径存在性：本文引用的现行文档、代码与工具路径（正则提取反引号内 `docs/`、`tools/`、`crates/`、`apps/` 路径共 20 个） | Python 脚本逐一检查存在 | 一致：12 个已存在；8 个为后续阶段计划产物（`crates/xy-reader-rule`/`js`/`source`、`apps/reader-desktop`/`reader-android`、`apps/xy-doctor`、`tools/engine_gate.py`、`docs/test/evidence/engine-slice/`），文中均标明后置/E1 新建，不计缺失 |
| 7 | 表格列数一致：本文全部 Markdown 表格；同时核对修改后的 013/009/索引/README 表格 | Python 脚本逐表按未转义 `\|` 计数 | 一致：014 14 表 0 处不一致；013 18 表 0 处；009 4 表 0 处；索引 2 表 0 处；README 1 表 0 处 |
| 8 | 版本与登记：本文登记总索引（v4.47）与 README（v4.47）；013 升"补充 2"（§11.1、§4.1.5 例外注记、§12/§12.2、§14 核查 18 项、§15）、009 升"增补 1"（顶部/非目标/前置/R-1/R-5/R-7/§4 G0/§5 风险/§6 复核/§7 变更记录） | 修改后脚本与文本检索核对版本号、登记行、表格列数 | 一致（索引 v4.47 已加 `XY-PLAN-014` 执行计划项与文档地图行；README 已加文档表行） |

**核查门槛**：以上 8 项全部通过后才算"落库完成"；未通过项不得标记完成。

---

## 12. 启动记录与当前状态

| 项目 | 内容 |
|---|---|
| 当前状态 | **E0–E5 已完成（2026-12-25）；E6 未开始（待用户确认进入 E6）**；E2 已落 `xy-reader-model` 拆分与 `xy-reader-rule`，E3 已落 `xy-reader-js`（21 个源文件、最大 294 行、默认 4 / 1–6 worker、每 job 新 Context），E4 已落 `xy-reader-net`（13 个源文件、最大 303 行、异步 reqwest H2+br、内存 Cookie、挑战三分类、`HttpFetcher` 同步端口、Host 切换，S-5a 证据），E5 已落 `xy-reader-source`（23 源文件、最大 378 行、编译缓存/五段管线/调度/CPU/阻塞池/健康度/合批/`SourceCache` 端口）与 Host `EngineBackend` 默认 `Native` + `Legacy` 回退、R-1/E5 回归与 S-7 子集，见 `XY-IMPL-034`/`035`/`036`/`037` |
| 启动确认 | **2026-12-25 用户确认“启动”**（E0 第 1 项）：按本计划 E0–E6 执行 1.0 前引擎切片；1.0 范围冻结为 `XY-SPEC-004` + VS-21 现状；G0 判据与 No-Go 预案按 §7（已写入 `XY-PLAN-009` R-7）；`XY-PLAN-009` R-1 验收集随 E0 启动 |
| 下一步（启动后） | **待用户确认进入 E6**（1.0 发布衔接、G0 Go/No-Go 与冻结，`XY-PLAN-014 §5 E6`，与 `XY-PLAN-009` R-7 合并）；E5 已完成项见下 |
| E1 完成（2026-12-25） | 文档闸门：`XY-ADR-0012`/`0013` 新建；`XY-ARCH-007 v1.3`、`XY-ARCH-010 v1.1`、`XY-ARCH-011 v1.1`、`XY-ENG-001/002 v1.1`、`XY-SPEC-003 v1.5`、`XY-SPEC-005 v0.2`、`XY-COMPAT-001 v0.5`、`XY-ARCH-009`/`XY-SPEC-006/007` 补注、`XY-ADR-0008` 加注、`XY-PLAN-011` 归档；夹具 `docs/compat/engine-slice-200/manifest.json`（200/4458，seed 20261225）；基准 `tools/engine-bench` + 基线 `docs/test/evidence/engine-slice/e1/engine_bench_baseline_20261225.md`；门禁 `tools/engine_gate.py` 通过（errors=0）并写入 `.github/workflows/ci.yml`；Spike `docs/plan/spike-reports/S-1.md`（6/6 通过）、`S-2.md`（维持 D3、默认 4 线程） |
| E1 进入条件 | 2026-12-25 已满足（用户确认启动）；基线快照提交 `2abcc06`（五 crate 172 / 根 310 / 切片 18 / `app.slint=686`，`ui_gate` 通过） |
| E2 完成（2026-12-25） | `xy-reader-model` 拆分 + `xy-reader-rule`（`ir/` + `exec/`，按 `XY-SPEC-005 v0.2（校订 1）`：`@@` 模板标志、`%%` Interleave、连接符/模板上下文/JS 指令校验、URL options 与 unsupported 诊断、Java 正则语义、`<,{{page}}>`）；S-3 diff **81** 全部四分类归因（legacy_bug 28 / unsupported_1_0 53 / implementation_gap 0 / unexplained 0）；S-4 维持 D2 简化子集；基准 7 项 eval 均不劣于旧引擎；根 346 passed、切片 18 passed、`engine_gate`/`ui_gate`/fixture 通过、`apps/reader-slice/ui` 零 diff；证据 `docs/test/evidence/engine-slice/e2/`、报告 `S-3.md`/`S-4.md`、记录 `XY-IMPL-034`；**待用户确认进入 E3** |
| E3 完成（2026-12-25） | 新建 `xy-reader-js`（`rquickjs 0.13`、每线程 Runtime/每 job Context、默认 4 / 1–6 worker、3s/64MB 超时与重建、端口化 `HttpFetcher`/`CookieStore`/`RuleBridge`），宿主 API 按 92 项对照：77 支持、15 登记不支持；Host 过渡适配 `SharedCookieStore`/`LegacyHttpFetcher`/`HostRuleBridge`；`java.ajax` 401 与旧实现一致、Challenge 单次不重试、Cookie 共享、取消/超时映射；新增 14 + Host 7 测试，旧 `xy-js`（升 rquickjs 0.13）6 项全过；压测 1/4/6 worker 与 ajax 本地回环 4/6 worker（1000 次/组）并回填 013 §6；根 367 / 切片 18 / `engine_gate`/`ui_gate`/fixture 通过、`apps/reader-slice/ui` 零 diff；证据 `docs/test/evidence/engine-slice/e3/`、API 表 `E3-JS-API-对照表.md`、记录 `XY-IMPL-035`；E4 已完成（见下行） |
| E4 完成（2026-12-25） | 新建 `xy-reader-net`（共 21 个 `.rs`（13 src + 7 tests/support + 1 example）、2887 行，`src/client.rs` 303 行；`reqwest 0.12` rustls/http2/brotli/gzip + tokio；内存 CookieStore、`enabledCookieJar` 与 JS/Host 共用、限流解析、挑战三分类、重试退避、URL options、`<,{{page}}>` 模板修复）；Host 删除旧 `LegacyHttpFetcher`/`SharedCookieStore` 适配文件并切到 `NetHttpFetcher`/`MemoryCookieStore`；net 29 + Host 装配 2 + 规则 3 + model 1 测试；S-5a 本地回环 `h2c_br` 12117.6 ops/s（p50 0.305 / p95 0.523 / p99 0.825 ms）、`h1_identity` 15172.1 ops/s（p50 0.456 / p95 0.950 / p99 1.516 ms），证据 `docs/test/evidence/engine-slice/e4/`；根 402 passed / 切片 18 passed / `engine_gate`/`ui_gate`/fixture 通过、`apps/reader-slice/ui` 零 diff；记录 `XY-IMPL-036`；**待用户确认进入 E5** |
| E5 完成（2026-12-25） | 新建 `xy-reader-source`（23 src + 3 tests + harness + 2 文件示例，共 29 `.rs`/5246 行，最大 378 行；依赖 `xy-reader-model`+`xy-reader-rule`+tokio/serde/serde_json/regex，端口注入 JS/Net/Cache）；`CompiledSource` 缓存、五段管线（含 explore/正文清洗/替换链）、`priority_order` 调度、三层许可（源/作业/host）、有界 `CpuPool` 与共享阻塞池、`AppScope`/取消、健康度、失败归一化（Challenge/RateLimited）、20 源流式合批（尾批立即刷新）、`SyncSource`；Host 新增 `EngineBackend::{Legacy,Native}`（默认 Native）、`NativeBookDiscovery`/`NativeChapterSource`/`HostSourceCache`，旧入口与 `source_bridge` 保留；R-1 2 项（默认 Native）与 `e5_native_source_host` 3 项（Native 全流程/清缓存重开、Legacy 回退演练、Reader 异步入口回归）通过；S-7 子集 20 源 P50 53/P95 85 ms、含 ajax、CPU 池 1/4 worker、取消 0 ms、RSS +6.04 MB，证据 `docs/test/evidence/engine-slice/e5/`；根 **419** passed / 切片 18 / `engine_gate`/`ui_gate`/fixture 通过、`apps/reader-slice/ui` 零 diff；记录 `XY-IMPL-037`；**待用户确认进入 E6** |

---

## 13. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0（E0 启动） | 2026-12-25 | 用户确认“启动”，E0 落库：状态行改为已启动（E0 完成、E1 进行中）；§5 E0 四项核查勾选；§12 启动记录补确认日期/结论/E1 进入条件；同步 `XY-PLAN-009`（含 R-7 G0 检查单）、`XY-PLAN-013 §11.1`、总索引（v4.48）、README；前置基线快照提交 `2abcc06` |
| v1.0（同步补记） | 2026-12-25 | 同步并行落库的 `XY-IMPL-032`（Reader 路径异步化）：基线 172/310/18、`RequestGenerations` 9 槽、K5/E5 改为沿用 `XY-IMPL-032` 只做回归与耗时验证（不做第二切片）；补记 013 补充 2、009 增补 1、索引 v4.47、README v4.47 登记，§11 8 项核查按脚本实跑结果填实 |
| v1.0 | 2026-12-25 | 首次成文：把 `XY-PLAN-013` 裁剪为 1.0 前最小引擎切片（K1–K6）；给出 E0–E6 七阶段（动作/核查/退出/回退）、crate 与功能范围切分、现状与切换点接线、§6 文档闸门（冲1–冲7/张1/张3/张4/缺2/缺4 进 E1 等）、§7 与 009 R-1～R-7 衔接、G0 Go/No-Go、风险与回退、与 013 的差异登记、统一验收命令与 8 项落库核查 |
| v1.0（E2 完成） | 2026-12-25 | E2 全部检查项 `[x]`：`xy-reader-model` 拆分、`xy-reader-rule` 新建（含补充 1 的 `@@` 模板标志/`%%` Interleave/连接符同种/JS 指令/URL options/正则 Java 语义/四分类差分）、S-3（5761 case、diff 81 全部归因）、S-4（维持 D2 子集并回填 SPEC §3.4）、E2 基准证据、`XY-IMPL-034`；根 346 / 切片 18 / 门禁通过；同步 013 §6/§9、SPEC §3.4/§8、ENG-002 allowlist、索引与 README；等待用户确认进入 E3 |
| v1.0（E1 完成） | 2026-12-25 | E1 全部检查项 `[x]`：文档闸门关闭冲1–冲7/张1/张3/张4/缺2/缺4（9 份文档升版+2 新建 ADR+3 份补注+PLAN-011 归档）；200 源夹具、criterion 基准骨架与旧引擎基线、`tools/engine_gate.py` 与 CI 骨架；S-1（6/6，rquickjs 0.13 零源码改动）、S-2（Context 91.8µs/job，隔离测试新 Context 无泄漏，维持 D3 默认 4 线程）；实施记录 `XY-IMPL-033`；等待用户确认进入 E2 |
| v1.0（补充 1） | 2026-12-25 | 按 `Legado-with-MD3` 开发文档完成文档校订并同步本计划：E2 动作/核查改为 `@@` 为 `{{}}` 模板标志、`%%` 为交替取值 `Interleave`，补模板上下文/位置/同种连接符/`@put/@get` 校验与差异四分类；§3.3 增 MD3 扩展后置清单（登录 UI/WebView/`sourceRegex`/`webJs`/TTS/字典/TXT/首页模块/关联书籍/字体/图片解密/`themeAware`/`bookInfoInit`/`purchaseAction`）；E4 增 URL options `retry/proxy/type` 映射或显式 `Unsupported` 与 `<,{{page}}>` 测试；生产代码未改 |
| v1.0（E3 完成） | 2026-12-25 | E3 全部检查项 `[x]`：新建 `xy-reader-js`（21 个源文件、最大 294 行；`rquickjs 0.13`；每线程 Runtime/每 job Context；默认 4、clamp 1–6；3s/64MB 与重建；宿主 API 92 项对照 77 支持/15 登记不支持；Host 过渡适配 `SharedCookieStore`/`LegacyHttpFetcher`/`HostRuleBridge`）；`java.ajax` 401 本地回环与旧实现一致、Challenge 不重试不交互、Cookie 共享；新增 14+Host 7 测试、旧 `xy-js` 升 0.13 后 6 项全过；压测 1/4/6 worker 与 ajax 回环 4/6（各 1000 次）并回填 013 §6；根 367 / 切片 18 / 门禁通过；记录 `XY-IMPL-035`、API 表 `E3-JS-API-对照表.md`、证据 `docs/test/evidence/engine-slice/e3/`；等待用户确认进入 E4 |
| v1.0（E4 完成） | 2026-12-25 | E4 全部检查项 `[x]`：新建 `xy-reader-net`（21 `.rs`、2887 行、最大 303 行；reqwest 0.12 rustls/http2/brotli/gzip + tokio；内存 Cookie、挑战三分类、重试退避、URL options、`<,{{page}}>`）；Host 切换并删除旧过渡适配；测试 +35（根 402 / 切片 18）；S-5a 基准与 JSON/MD 证据回填 013 §6；`XY-IMPL-036`、ENG-002/索引/README 同步；等待用户确认进入 E5 |
| v1.0（E5 完成） | 2026-12-25 | E5 全部检查项 `[x]`：新建 `xy-reader-source`（`CompiledSource` 缓存、五段管线/清洗、调度与三层许可、CPU/阻塞池、`AppScope` 取消、健康度、失败归一化、20 源流式合批、`SyncSource`、`SourceCache` 端口）；Host 切 `EngineBackend::Native` 默认并保留 `Legacy` 回退/`source_bridge`；R-1 2 项、E5 Host 3 项、源引擎 14 项、切片 18 项通过；S-7 子集与 Native/Legacy 耗时观测写入 013 §6/§9 与 `XY-IMPL-037`；根 419 / `engine_gate`（23 members，source 29 `.rs`/最大 378 行）/`ui_gate`/fixture 通过，UI 零 diff；`XY-ENG-002` allowlist 与索引/README 同步；等待用户确认进入 E6 |
