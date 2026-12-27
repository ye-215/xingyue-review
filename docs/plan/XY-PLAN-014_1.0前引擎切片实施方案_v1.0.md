# XY-PLAN-014：1.0 引擎切片与 M5 结构收口实施方案 v1.0

| 项目 | 内容 |
|---|---|
| 编号 / 版本 | XY-PLAN-014 v1.0（**补充 2：按 `XY-ADR-0015` 将 013 M5 前置到 1.0 内，新增 E6-M5 与 G0-A/G0-B 双门**；保留原文件名 `XY-PLAN-014_1.0前引擎切片实施方案_v1.0.md` 以兼容既有链接） |
| 日期 | 2026-12-25 |
| 状态 | **M5-5 旧引擎与 Legacy 退场已完成（2026-12-27，`task/m5-5-417d314`，实现 `f98d456`，`XY-IMPL-056`，`remote-m5-5.md`，已合入 `main abb950b`；M5-6/M5-7/E6 与 G0-B 未开始）**。历史：已启动（2026-12-25 用户确认启动；E0–E5 已完成并提交 `37fb6cc`；2026-12-25 用户确认将 M5 前置到 1.0 前（`XY-ADR-0015`）；2026-12-26 M5-1 实测完成（HEAD `91f7596`），G0-A 复核六维全部 Pass，**用户已确认 G0-A = Go（2026-12-26）并确认并发 UI WIP 不属于本任务**；M5-2 已完成（2026-12-26，`0a812bc`）；M5-3 已完成（2026-12-26，`ea8ac8b`）；M5-4 已实现并提交（2026-12-27，`b8b163a`，`XY-IMPL-055`；根 484 + local 15 通过、`engine_gate` v1.4 0/0、UI/schema 零改动，切片 `cargo check --tests` 通过、8 GiB 主机基于 `a1c8a89` 补跑全量 24 passed / 2 ignored 通过）；并行 `XY-PLAN-015` Phase 0–8 与旧兼容排版生产回退路径清理已完成并提交（2026-12-27，`dfb7c46`/`332ebb4`/`d8f9316`：仅人工 UI 验收与计划关闭待用户确认）**：1.0 交付完整 `XY-PLAN-013` 目标架构（M0–M5），功能范围/UI 视觉/schema v11 仍冻结；旧四件与 app `test-support` 的 `Legacy` 回退保存在 E6-M5-5 退场（`platform::source_bridge` 已于 M5-3 删除），不再保留运行时 `Legacy` 回退 |
| 性质 | 实施计划（不占 VS 编号）；`XY-PLAN-013 §11.1（补充 4）` 的执行文件，与 `XY-PLAN-009`（1.0 发布收口）配套使用 |
| 上位依据 | `XY-ADR-0015`（1.0 纳入 M5 与双门）；`XY-PLAN-013 v1.0（补充 4）`（D1–D4、§4–§10 的 M0–M5、§11.1）；`XY-PLAN-009 v1.0（增补 2）`（R-1～R-7 与 G0-A/G0-B） |
| 直接约束 | `XY-ADR-0012/0013/0015`、`XY-ARCH-005/007 v2.0/008/009/010/011`、`XY-DESIGN-005/006`（UI 零改动）、`XY-SPEC-003/004/005/006/007`、`XY-COMPAT-001`、`XY-ENG-001/002`、`XY-IMPL-031/032` |
| 事实基线（2026-12-27，M5-4 后，实现提交 `b8b163a`，切片全量补跑 `7fd2c3c`） | **M5-6 后（任务分支 `task/m5-6-8fe4252`，基线 `8fe4252`）：members=15（11 目标 `xy-reader-*` + `apps/xy-doctor` + 3 spike），根 workspace 88 目标 403 passed / 0 failed（含 `xy-doctor` 7 项；root 权限 1 项由 `nobody` 复验通过）、桌面壳 `apps/reader-desktop` 24 passed / 2 ignored、`engine_gate` v1.6 0/0、旧 `xy-*` 边 0、`ui_gate` 741 0/0、schema v11 无 `0012+`、UI 49 文件哈希一致；fixture 私有语料与 Android NDK 环境受限未执行**。历史 M5-5 后（任务分支 `task/m5-5-417d314`，实现 `f98d456`）：members=14，根 workspace 84 目标 396 passed / 0 failed（root 权限 1 项由 `nobody` 复验通过）、切片 24 passed / 2 ignored、`engine_gate` v1.5 0/0、旧 `xy-*` 边 0、`ui_gate` 741 0/0、schema v11 无 `0012+`、UI 零改动；fixture 私有语料与 Android NDK 环境受限未执行**。以下为 M5-4 后历史基线：根 workspace **484 passed / 0 failed**（106 个测试目标，不含 `xy-reader-local`；`xy-reader-local` 独立 15 passed）；`apps/reader-slice` 8 GiB 主机基于 `a1c8a89` 全量重跑 **24 passed / 0 failed / 2 ignored**（2 ignored 为预期 live network 与 Phase 6 性能基准；本机 4 GiB 仍仅做 `cargo check --tests` 通过）；`app.slint=741`（冻结上限 760）；`engine_gate` **v1.4** errors=0（22 members，9 个引擎 crate：`model/text/local/render/rule/js/net/source/store`）；Android 11 个核心 crate `aarch64-linux-android` check rc=0；schema 仍 v11、无 `0012+`；M5-2 已将 core/feature/host 合并为 `xy-reader-app`，M5-3 已完成 `xy-reader-store` 与 platform 去 `source_bridge`，M5-4 已完成旧 `xy-text/local/render` → `xy-reader-text/local/render` 迁移并删除 store `compat-ports`；生产壳层 Native-only，Legacy 仅 app `test-support` 回退对照；旧四件（`xy-js 9122 + xy-source 3251 + xy-rule 2238 + xy-net 841 = 15452` 行）与 app `test-support` Legacy 回退待 M5-5 退场（`platform::source_bridge` 已于 M5-3 删除）；E5 后历史基线（419/105 目标/18/686/23 members）见 §12 |
| 与 `XY-PLAN-011` 关系 | 沿用 `XY-PLAN-013`：以新引擎路线取代 `XY-PLAN-011` 的规则引擎范围；E1 已创建 `XY-ADR-0012` 并把 `XY-PLAN-011` 标为归档，不按 I-0～I-6 并行开发 |
| 一句话 | **1.0 = 原功能范围（`XY-SPEC-004` + VS-21，页面/UI/数据契约不改）+ 完整 013 目标架构（M0–M5：11 个 `xy-reader-*` crate + `apps/reader-desktop` + `apps/xy-doctor`；旧四件与 app `test-support` 的 `Legacy` 回退在 E6-M5-5 退场，`platform::source_bridge` 已于 M5-3 删除）** |
| 阅读顺序 | §1 摘要 → §3 范围切分 → §5 阶段 E0–E5（已完成）→ E6-M5（M5-0～M5-7，含 G0-A/G0-B）→ E6（最终发布门）→ §6 文档闸门 → §7 G0 双门 → §9 与 013 的差异 |

---

## 1. 摘要

1. **切什么**：1.0 范围内完成两段——① E1–E5（已完成）把书源在线引擎换成新内核 `xy-reader-model/rule/js/net/source`；② **E6-M5（`XY-ADR-0015` 新增）**完成 `XY-PLAN-013` M5 结构收口：`xy-reader-app` 合并、`xy-reader-store` 迁移、`xy-reader-platform` 去 `source_bridge`、`xy-reader-text/local/render` 迁移、真实词典与订阅迁到新引擎/新网络、删除 `xy-rule/js/net/source` 等旧 crate、`apps/reader-slice` 改名 `apps/reader-desktop`、新增 `apps/xy-doctor`、门禁扩写。功能范围、UI 视觉/交互、schema 保持冻结，不新增页面/功能/数据表。
2. **怎么切**：8 个阶段 **E0–E6-M5–E6**：E0 启动与范围冻结 → E1 文档闸门 + 夹具/基准/门禁 → E2 `xy-reader-rule` → E3 `xy-reader-js` → E4 `xy-reader-net` → E5 `xy-reader-source` + Host 装配切换 → **E6-M5 结构收口（M5-0～M5-7）** → **E6 最终发布衔接与 G0-B**（原 E6 排在 E6-M5 之后）。每阶段按“动作 → 核查清单 → 退出条件 → 回退”推进，前一阶段未退出不得进入下一阶段。
3. **不切什么**：不做 L1 桌面 TLS 指纹档（`wreq`）/L2 WebView 回注/L3 外部 solver（`browser/` 只留接口与降级占位）；不改 `concurrentRate` 数据库列类型（M5-0 只收口文档/映射结论，不迁移）；不改任何 `.slint` 文件与 `XY-DESIGN-005/006` 交互；TTS/朗读（`XY-PLAN-012` P-06）、WebDAV（P-04）、备份扩展（P-12）、词典增强（P-10）、订阅增强（P-05）等一律 1.0 后；`apps/reader-android` 真机壳与 Android 新基线验收仍归 `XY-PLAN-010`，不因 M5 前置进入 1.0。
4. **回退分两段**：M5-5 删除旧四件前，Host 仍保留内部 `EngineBackend { Legacy, Native }` 可回退；M5-5 后旧四件归档到 git tag，回退方式改为检出 M5 前 tag/上一发布版本（schema 未变、无数据库回滚）。E6-M5 每个子阶段“迁一个、跑全量测试”，各留可回滚提交点。
5. **双门止损**：进入破坏性 M5 前先过 **G0-A**（真实外网 R-1 + Native-only 基线）；G0-A No-Go → 停止 E6-M5，按原 `XY-ADR-0012` 路径以 `Legacy` 发布 1.0；G0-A Go 后完成 M5，再以 **G0-B**（R-1～R-7 全量复跑 + M5 结构验收 + 发布门）决定是否发布 1.0；G0-B No-Go 不得发布，修复复验或按 M5 前 tag 整体回滚 E6-M5。**接受 1.0 相应延期与最终失去运行时 `Legacy` 回退的代价。**
6. **文档先行**：E1 已关闭原 1.0 切片的冲突（冲 7 + 张1/张3/张4 + 缺2/缺4）；M5 前置的调整已在 **M5-0** 落库：新建 `XY-ADR-0015`，升 `XY-ARCH-007 v2.0`，同步 `XY-PLAN-013（补充 4）`、`XY-PLAN-009（增补 2）`、`XY-ADR-0000 v1.5`、总索引与 README；M5 各子阶段所需文档变更按 §6 的阶段列在对应步骤前完成。

### 1.1 本计划的执行口径（K1–K7）

| 编号 | 决策 | 说明 |
|---|---|---|
| K1 | **1.0 交付 11 个目标 crate + 2 个 1.0 壳**：`xy-reader-model/rule/js/net/source/store/text/local/render/platform/app` + `apps/reader-desktop`、`apps/xy-doctor` | E2–E5 已完成前 5 个引擎 crate；E6-M5 完成其余 6 个目标 crate 的迁移/合并与壳改名；`apps/reader-android` 仍归 `XY-PLAN-010` |
| K2 | 旧引擎四件（`xy-rule/js/net/source`）与 `platform::source_bridge` 在 **E1–E5 与 G0-A 前保留**（Native 回退 + 词典/订阅现状实现）；**G0-A Go 后**：M5-3 已将词典/订阅迁入新 crate 并删除 `source_bridge`，M5-5 删除旧四件与 app `test-support` 的 `Legacy` 回退，逐个移出 members 并打归档 tag | 对 `XY-ADR-0012` 旧 K2（1.0 前不删、1.0 后 M5 删）的修订；M5-5 后无运行时 `Legacy`，回退靠 M5 前 git tag/上一发布版本 |
| K3 | **1.0 全程（含 E6-M5）不加/不改任何数据库 schema**（schema v11 不动，无 `0012+` 迁移） | `concurrent_rate` 的 `INTEGER/TEXT` 结论在 M5-0 以文档/映射方式收口，不据此改列；如确需迁移须另行用户批准；store 迁移（M5-3）必须保持迁移序列、备份/恢复、诊断报告等价 |
| K4 | 不改 `apps/reader-slice/ui/**`；M5-6 改名后 `apps/reader-desktop/ui/**` 内容等价；不改 `XY-ARCH-008`、`XY-DESIGN-005/006` 视觉/交互/路由/浮层 | `app.slint=741` 不变（上限 760，以 M5 入口实测为准并记录哈希）；UI 桥沿用 `XY-IMPL-031`/`XY-IMPL-032`（固定工作池 4 线程、队列 256、16ms 轮询、`RequestGenerations` 9 个代次槽）；M5-2 合并 app 时不得改 UI 行为，确需新控件须停下按 UI 流程另行确认 |
| K5 | Reader 在线路径沿用 `XY-IMPL-032` 异步边界（`begin_*/finish_*` 与 `open_reading_async`），E6-M5 不重做 | 合并进 `xy-reader-app` 后必须保持：主线程不阻塞、过期结果按 `reader_load` 代次丢弃、失败保留旧章/旧进度、加载/失败态不变；M5-2/M5-7 回归；`save_progress`/会话读写仍在 UI 线程（轻量 SQLite）不改 |
| K6 | 挑战只做三分类、失败归类与可读文案，不做 L1/L2/L3 回注 | `browser/` 在 1.0 仅接口与降级占位（不引入 WebView 依赖、不实现 L2）；`TlsHandshakeReset` 归 `Challenge` 不重试；`RateLimited` 可退避 |
| K7 | E6-M5 为不可逆的“单程结构收口”：M5-5 删除旧引擎后不再保留双引擎 | 进入 M5-2 前必须 G0-A Go；M5-2～M5-6 每步单独提交并跑全量测试（一次只迁一个能力），失败可回滚单步提交；M5-5 删除前打 M5 前 tag 与归档 tag |

---

## 2. 目标与验收标准（1.0 切片 + E6-M5）

| 编号 | 目标 | 验收方式 | 阶段 |
|---|---|---|---|
| G0 | **1.0 功能范围不变**：VS-01～VS-21 与 `XY-SPEC-004` 现有验收全部通过，不新增页面/功能/数据表 | 既有测试与 `ui_gate` 全绿；测试数只增不减；无 `0012+` 迁移 | E0–E6 |
| G1 | **书源行为等价**：搜索/发现/详情/目录/正文/换源在 200 源夹具与 R-1 验收集上与旧引擎一致；M5 删除旧引擎后 Native 仍通过真实外网 R-1 | S-3 差分报告（无未解释差异）+ E5 R-1 + M5 前/后 R-1 Native 记录（含真实外网） | E2、E5、M5-1、M5-5、M5-7 |
| G2 | **UI 主线程不阻塞**：`XY-IMPL-031`/`XY-IMPL-032` 异步边界在 `xy-reader-app` 合并后不退化；Reader 打开/切章/重试/换源后打开仍由后台任务执行 | 既有切片/宿主测试不降 + M5-2/M5-7 回归 + 主线程耗时/并发压测实测记录 | E5、M5-2、R-2 |
| G3 | **性能不劣于旧引擎/基线**：20 源并发搜索、含 JS/ajax 源、单页抽取、JS 单次调用、Context 创建、M5 后源引擎吞吐有基线且不劣化 | S-7 子集基线（E5 已有；M5-1 重跑 Native-only）+ M5-7 复测（写入 013 §6） | E4、E5、M5-1、M5-7 |
| G4 | **结构可交付**：E1–E5 的新引擎 crate 单向依赖、无平台判断、零旧 `xy-*`；E6-M5 后为 11 个目标 crate + 2 壳，`xy-reader-app` 只依赖 `xy-reader-model`，旧 `xy-*` 边为 0、无环 | `tools/engine_gate.py`（M5-6 扩写为 11 crate 目标矩阵）+ `cargo tree` + 文件长度棘轮 | E1–E5、M5-2～M5-6 |
| G5 | **分段回退**：M5-5 前可切回 `EngineBackend=Legacy`；M5-5 后可检出 M5 前 tag/上一发布版本，且无需回滚 DB/UI | E5 回退演练（已有）+ M5-1 记录 M5 前 tag；M5-7 验证按 tag 回退可恢复（文档/脚本演练） | E5、M5-1、M5-7 |
| G6 | **1.0 可发布**：`XY-PLAN-009` R-1～R-7 全量有结论 + G0-A、G0-B 均有记录与证据 | 1.0 发布准入报告（两门结论 + 证据索引） | M5-1、M5-7、E6 |
| G7 | **M5 结构收口成立**：11 crate 目标架构与 2 壳落地；词典/订阅迁到新 rule/js/net；旧四件与 `source_bridge` 归档删除；store 迁移后数据/备份/诊断等价 | M5-0～M5-7 核查全勾选；各步有实施记录与回滚 tag；用户确认 | E6-M5 |

---

## 3. 范围切分

### 3.1 目标架构项 × E1–E5 / E6-M5 / 1.0 后（对照 `XY-PLAN-013 §4.2`、`§10.1`）

| 013 目标项 | E1–E5（已完成） | E6-M5（1.0 内补完） | 1.0 后（013 后续） | 说明 |
|---|---|---|---|---|
| `xy-reader-model` | **做**：从 `xy-reader-core` 拆出模型/错误/ports；`core` 保留用例并 re-export | **M5-2**：吸收旧 `xy-domain` 类型；模型/端口保持唯一入口 | 维护 | E2 已完成拆分 |
| `xy-reader-rule` | **做**：IR + 执行器（E2） | **M5-3（提前完成）**：真实词典执行器迁入新 `xy-reader-rule/js`；M5-5 复核过渡差异并删除旧 `xy-rule` | 维护 | 旧 `xy-rule` 留作 workspace 归档来源，待 M5-5 移出 |
| `xy-reader-js` | **做**：旧 `xy-js` 宿主迁入 + 线程池 + `rquickjs 0.13`（E3） | **M5-3（提前完成）**：词典 JS 路径迁入新 `xy-reader-js`；M5-5 删除旧 `xy-js` | 维护 | 宿主语义不改；旧 `xy-js` 待 M5-5 移出 |
| `xy-reader-net` | **做**：异步 reqwest+tokio+rustls/http2/brotli、内存 CookieStore、挑战三分类（E4） | **M5-3（提前完成）**：订阅 `RealFeedFetch` 迁入新 `xy-reader-net::feed`；M5-5 删除旧 `xy-net` | `wreq` L1、L2 WebView、L3 solver（S-5b、S-6） | 不改任何 DB 列；旧 `xy-net` 待 M5-5 移出 |
| `xy-reader-source` | **做**：`CompiledSource` 缓存、五段 pipeline、调度器、CPU 池、健康度、失败归一化、流式合批（E5） | M5-3 store 收拢后写库端口改为 `xy-reader-store` 同语义端口；M5-7 复测 | 合批事务优化评估 | E5 已默认 Native |
| `xy-reader-store` | 不做：继续 `xy-reader-data` + `platform/database` | **M5-3**：`xy-reader-data` + platform 的 DB/备份/诊断实现 → `xy-reader-store`；schema v11 与迁移序列不变，备份/恢复/诊断等价 | store 层优化 | 不新增表/迁移 |
| `xy-reader-text` / `local` / `render` | 不做：继续旧 `xy-text`/`xy-local`/`xy-render` | **M5-4**：迁移为 `xy-reader-text`/`xy-reader-local`/`xy-reader-render`（git mv 级、行为等价） | 业务增强另立计划 | 排版、本地书、翻页零行为改动 |
| `xy-reader-platform` | 保留系统能力与 `source_bridge/` | **M5-3**：删 `source_bridge/` 与旧 crate 依赖，迁词典/订阅解析；加 `lifecycle.rs` 驱动 `AppScope`；`browser/` 仅接口与降级占位 | L2 WebView/浏览器实现（S-6） | 不引 WebView 依赖 |
| `xy-reader-app` | 不做：保留 `xy-reader-feature`、`xy-reader-host` | **M5-2**：`xy-reader-core` 剩余用例 + `xy-reader-feature` + `xy-reader-host` → `xy-reader-app`；只依赖 `xy-reader-model` 端口；组合根归壳层/平台；保持 `RequestGenerations` 9 槽 | 新功能 | UI 行为不变 |
| `apps/reader-slice` | 唯一 UI 壳（UI 零 diff） | **M5-6**：改名 `apps/reader-desktop`（UI 内容与视觉不变，`app.slint=741`） | Windows/桌面专项按 `XY-PLAN-010` | 只改路径与引用/门禁 |
| `apps/xy-doctor` | 不做 | **M5-6**：新建（环境/DB/缓存/书源/诊断，只读优先） | 功能增强 | 不新增 UI 页面 |
| `apps/reader-android` / 旧 `apps/android` | 不做 | **不属于 E6-M5** | 归 `XY-PLAN-010` | 1.0 不交付 Android 新壳 |

### 3.2 功能域 × E1–E5 / E6-M5 / 1.0 后

| 功能域 | E1–E5 状态 | E6-M5 处理 | 1.0 后 |
|---|---|---|---|
| 搜索（多源）、发现（分类/书单）、详情、目录、正文、换源 | 切到新 rule/js/net/source（Host `EngineBackend::Native` 默认） | 随 app/store 合并迁路径、回归；M5-5 后只走 Native；M5-7 复跑 R-1～R-7 | — |
| 书源导入/编辑/启停/分组（含 Legado JSON 兼容） | 模型/存储不变，回归 | M5-2 吸收 `xy-domain`、M5-3 迁移到 `xy-reader-store`；行为与数据不变 | 增强另立计划 |
| 在线原始缓存（raw cache）与清理 | 走现有 `SourceCache`/`CacheStore` 端口 | M5-3 端口归 `xy-reader-store`（同语义、不新增表）；清理/统计等价 | 优化评估 |
| 词典查词（真实规则） | 保持 `platform::source_bridge::RealDictionaryExecutor`（旧 `xy-rule`+`xy-js`），回归 | **M5-3（提前完成）**：真实词典执行器迁到新 `xy-reader-rule/js`，删除旧实现；保持查询结果/错误语义一致并回归；M5-5 复核关闭过渡差异 | P-10 增强另行 |
| 订阅 RSS/Atom 抓取 | 保持 `platform::source_bridge::RealFeedFetch`（旧 `xy-net::parse_feed`），回归 | **M5-3（提前完成）**：订阅抓取/解析迁到新 `xy-reader-net`，删除旧实现；保持条目/错误语义一致并回归；M5-5 复核关闭过渡差异 | P-05 增强另行 |
| 本地书、排版、翻页、阅读统计、书签、外观、规则管理、备份/恢复/诊断 | 零改动回归 | M5-3/4 仅结构迁移到 `xy-reader-store/text/local/render`；行为、UI、DB 不变；备份恢复/清缓存/删书级联回归 | P-12 备份扩展等另行 |
| 语音/TTS、WebDAV、AI、笔记、首页个性化、系统分享 | 不在 1.0 范围 | 不做 | `XY-PLAN-012` P-06、P-04、P-07、P-09、P-08、P-11 |
| 登录态与凭证安全存储 | 不在 1.0 范围 | 不做；新 net 只做内存会话 CookieJar | P-01 |

### 3.3 明确不做清单（1.0 切片 + E6-M5 非目标）

- `XY-PLAN-013` 中 1.0 后能力：L1 桌面 TLS 指纹档（`wreq 0.16.5`）、L2 平台 WebView 回注/浏览器实现（`browser/` 只做接口与降级占位）、L3 外部 solver；S-5b、S-6；
- 任何 `concurrentRate` 数据库列类型迁移或任何 `0012+` 迁移（M5-0 只落文档/映射结论，不动 schema）；
- IR 持久化、内容寻址 Blob、`zstd`/DoH/Happy Eyeballs、`catch_unwind` 隔离与 `panic=abort` 评估、插件机制；
- `XY-PLAN-012` P-01～P-12 全部（含 P-06 TTS/朗读、P-04 WebDAV、P-12 备份/诊断扩展、P-10 词典体验、P-05 订阅增强）；
- MD3 开发文档中但不属 1.0 承诺的扩展：登录 UI/`loginUrl`/`loginCheckJs`、WebView/`sourceRegex`/`webJs`、TTS/字典/TXT 目录、`homepageModules`/`relatedBooks`、字体解析、图片解密、`themeAware`、`bookInfoInit`、`purchaseAction`；词典与订阅仅迁移到新引擎，不做功能增强；
- 新页面/新功能/新数据表；`apps/reader-slice/ui/**` 任何改动（M5-6 改名为内容等价重命名，不做视觉/交互调整）；任何 `XY-ARCH-008`/`XY-DESIGN-005/006` 视觉或交互改动、任何新 Route/Overlay；
- `apps/reader-android` 新壳、旧 `apps/android` 改造与 Android 真机验收（归 `XY-PLAN-010`）。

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

### 4.2 E5 退出后的接线（当前，G0-A / E6-M5 前）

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
- `EngineBackend` 是 `xy-reader-host` 的内部构造参数（开发/回退/测试用），不暴露为用户 UI 开关；E5 后默认 `Native`，`Legacy` 保留到 M5-5 删除旧引擎之前。
- 补充 2 起：本节仅代表 G0-A 前的过渡状态；E6-M5 退出后的最终接线见 §4.3。

### 4.3 E6-M5 完成后的接线（1.0 最终，G0-B 前）

```text
apps/reader-desktop（原 apps/reader-slice 改名；ui/** 内容等价，app.slint=741；AsyncTasks 契约不变）
        ▼
xy-reader-app（xy-reader-core 剩余用例 + xy-reader-feature + xy-reader-host 合并；只依赖 xy-reader-model 端口）
  ├─ 在线引擎实现（壳层/平台组合根注入）：xy-reader-source → xy-reader-rule / xy-reader-js / xy-reader-net
  ├─ 存储与平台：xy-reader-store（DB/备份/诊断/缓存）；xy-reader-platform（系统 + lifecycle.rs + browser/ 接口占位）
  ├─ 文本/本地/渲染：xy-reader-text / xy-reader-local / xy-reader-render
  └─ 词典/订阅：真实执行器经新 xy-reader-rule/js 与新 xy-reader-net（无 source_bridge）
apps/xy-doctor：环境/数据库/缓存/书源/诊断命令（经 app/store 只读优先）
旧 xy-rule/js/net/source、xy-text/local/render/storage/domain、xy-cli、xy-reader 与 source_bridge：已移出 members 并归档 tag
```

- `xy-reader-app` 不依赖任何实现 crate；`xy-reader-platform` 不再依赖旧 `xy-*`；`EngineBackend` 与 `source_bridge` 已删除；回退方式为检出 M5 前 tag/上一发布版本（schema 未变）。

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
  1. **文档与 ADR**（逐条见 §6）：新建 `XY-ADR-0012`（新引擎立项 + 1.0 前切片白名单 + 取代 `XY-PLAN-011` + 归档说明）与 `XY-ADR-0013`（JS 线程/Runtime/Context 模型）；修订 `XY-ARCH-007`（E1 当时升 v1.3：允许新增 5 个引擎 crate；补充 2 后已由 v2.0 更新为 11 crate 目标白名单）、`XY-ARCH-010`、`XY-ARCH-011`、`XY-ENG-001/002`、`XY-SPEC-003`（v1.5）、`XY-SPEC-005`、`XY-COMPAT-001`（v0.5）；`XY-ADR-0008` 加注；`XY-PLAN-011` 标为归档；`XY-SPEC-006/007` 加注"1.0 不改 schema，`concurrent_rate` 类型 1.0 后定论"。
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
- **退出**：全部勾选 + 用户确认（✅ 2026-12-25 完成，见 `XY-IMPL-037`）；Host 默认 `EngineBackend::Native`；旧引擎与 `source_bridge` 暂留，作为 G0-A 前回退与词典/订阅现状实现，待 E6-M5 的 M5-5 退场（补充 2 修订）。
- **回退**：改 `EngineBackend` 回 `Legacy` 重启即可（无数据变更需回滚）；R-1 冒烟通过作为回退完成判据。

### E6-M5 结构收口（013 M5 前置；`XY-ADR-0015`；M5-0～M5-7）

> 进入条件：E0–E5 已完成（`XY-IMPL-037`）；M5-0 文档/基线冻结完成；**M5-2 及之后的破坏性步骤必须先取得 G0-A Go**。不变量：功能范围冻结（`XY-SPEC-004` + VS-21）、UI 视觉/交互不改（`app.slint=741`，上限 760）、schema v11 无 `0012+` 迁移、`RequestGenerations` 9 槽与 Reader 异步边界不变。所有子阶段按“迁一个、跑全量测试、单独提交”推进，提交信息按主题区分。

#### M5-0 文档与基线冻结（不碰生产代码）

- **动作**：
  1. 新建 `XY-ADR-0015` 并登记 `XY-ADR-0000 v1.5`（存档 v1.4）、`XY-ADR-0012` 加修订提示；落库 `XY-PLAN-014（补充 2）`、`XY-PLAN-013（补充 4）`、`XY-PLAN-009（增补 2）`、`XY-ARCH-007 v2.0`（存档 v1.3）、总索引与 README；`XY-ARCH-008` 等其余目标文档按 §6 在各自阶段前更新。
  2. 旧 crate 引用盘点（按 2026-12-25 现状）：`xy-reader-platform/Cargo.toml` 直接依赖旧 `xy-text/local/domain/net/source/js/rule` 7 项；`xy-reader-host/Cargo.toml` 依赖 `xy-domain` 与可选 `legacy-engine = ["xy-js","xy-rule"]`；`source_bridge` 承担 `RealDictionaryExecutor`（旧 `xy-rule`+`xy-js`）与 `RealFeedFetch`（旧 `xy-net::parse_feed`）；新基线及切片中旧 crate 名引用文件数：domain 5、text 2、local 2、net 8、source 5、js 17、rule 9。落盘盘点清单（文件路径、用途、迁移步骤、退场步骤）。
  3. 冻结 M5 前基线快照：根 `419 passed`（105 测试目标）、切片 `18`、`engine_gate`（23 members）、`ui_gate`（`app.slint=686`）、`apps/reader-slice/ui/**` 文件哈希、schema v11、备份/恢复/诊断样例输出、fixture 200 源结果、`cargo tree` 依赖图；写 `docs/test/evidence/engine-slice/e6-m5/m5_baseline_snapshot_20261225.md`。
  4. 收口 `concurrentRate` 类型结论（`book_sources.concurrent_rate` 当前 INTEGER、`subscriptions` TEXT）：在 `XY-SPEC-006/007` 加 M5 结论注记（保留 v11 与现有映射，不做 `0012+` 迁移）；若未来需迁移，另立 ADR/计划。
  5. 按 §6 为 M5-2～M5-7 排出文档更新清单并标出阶段负责人/核查命令。
- **核查**：
  - [x] `XY-ADR-0015`、`XY-ADR-0000 v1.5`、`XY-ADR-0012` 修订提示、`XY-PLAN-013/014/009` 补充、`XY-ARCH-007 v2.0`、总索引、README 全部落库且相互引用可解析；
  - [x] 旧版本文件已移入 `docs/archive/`（ADR-0000 v1.4、ARCH-007 v1.3），现行链接无 404；
  - [x] 旧 crate 引用盘点清单与依赖图落盘（`docs/test/evidence/engine-slice/e6-m5/m5_legacy_crate_inventory_20261225.md`、`m5_cargo_tree_{platform,host}_20261225.txt`），覆盖根成员、platform/host/app 依赖与 `source_bridge` 两处真实实现；
  - [x] M5 前基线快照（测试 419/105 目标、切片 18、`engine_gate` 23 members、`ui_gate` `app.slint=686`、UI 25 文件哈希、schema v11、备份/恢复/诊断样例、fixture 200 源 OK）已生成且与事实基线一致（`m5_baseline_snapshot_20261225.md`）；
  - [x] `concurrent_rate` 类型结论已记录且明确“不迁移”（`XY-SPEC-006/007`）；M5 文档闸门表无遗漏阶段（§6.2 + §6.2.1）；
  - [x] 隔离干净 worktree（`/tmp/xy-m5-clean`，`fc90a85`）无脏文件、无代码/UI 改动，全部实测在该 worktree 完成；本轮 M5-0 提交仅含文档/证据。
  - [ ] **（外部阻塞）**主工作区 `git status` 除已知未跟踪 `docs/design/ui-prototype-paper-ink-v2-win.html` 外无其他脏文件：M5-0 期间另一会话并发进行 `apps/reader-slice` UI 改造 WIP（`ui/**` 多页面、`src/layout.rs` 修改及 `components/AppTopBar.slint`/`PaperControls.slint` 等未跟踪文件，持续变化；非本轮改动，未回退/修改/纳入）；M5 期间不得把该 WIP 提交或作为基线。
- **退出**：隔离干净基线口径下 6/6 通过；M5-0 文档/证据提交后进入 M5-1 实测；主工作区并发 UI WIP 单列为外部阻塞，不阻塞 M5-1 证据采集，但 M5-1 判定与 M5-2 动工前须确认其不属于本任务或已另行处置。
- **回退**：仅文档改动，可整体回退该提交；不影响生产代码。

#### M5-1 真实外网 R-1、Native 基线与 G0-A 前置准入（不删旧代码）

- **动作**：
  1. 打 `pre-e6-m5` 基线 tag（当前 `37fb6cc` 或 M5-0 文档提交）；保护 `EngineBackend::Legacy` 仍可用。
  2. 执行 **真实外网 R-1 验收集**：通过真实 HTTP(S) 访问真实公网书源，覆盖「导入 → 搜索 → 详情 → 加书架 → 更新目录 → 正文 → 换源 → 缓存清理」与失败分类；分别记录 `Native` 与 `Legacy` 结果（至少一份真实站点 Native 通过记录；不得用进程内模拟传输替代真实外网；真实站点不可用/被拦截须写明原因并判 G0-A No-Go，除非用户书面豁免并接受无外网证据）；失败按站点/网络/规则分类，不带病算通过。
  3. 重跑 **Native-only S-7 基线**（20 源及以上、含 ajax、CPU 池 1/4 worker、取消、内存/主线程耗时）；记录与 E5 子集的差异（真实外网 vs 本地回环要分列，不混合宣称）。
  4. 跑全量验收：根 `cargo test --workspace`、切片 `cargo test`/`cargo build`、两 workspace `cargo fmt --check`、`engine_gate.py`、`ui_gate.py`、fixture 200 OK、schema v11 断言；确认无 `0012+`。
  5. 复核基线快照（备份/恢复/诊断/清缓存/删书级联）与 UI 文件哈希未变；按 §7 六维（等价性/性能/稳定性/数据与安全/发布阻塞/文档）填写 G0-A 判定（初始 `g0a_readiness_20261225.{md,json}`，修复后复核 `g0a_readiness_20261226.{md,json}`）；提交用户确认。
- **核查**：
  - [x] 真实外网可访问且 R-1 全链路 `Native` 通过（固定验收集：潇湘 `#2` + 墨坛 A，10/10 步 OK、`attempts=1`、`fixture_fetches=0`）；`Legacy` 对照已记录（主源连续 4 次尝试“网络连接失败”，7 条墨坛结果，未取得全链路）；
  - [x] Native-only S-7 基线（20 源+ajax、CPU、取消、内存）于 `91f7596` 重跑完成并落盘（P50 50/P95 82/max 88/wall 93ms，CPU 1w 190/4w 169ms，取消 30ms/响应 0ms，RSS 3840→9856→13964KB），无劣化；Host 主线程短时采样完成；
  - [x] 根测试 **424 passed**（≥419）、切片 **18 passed**、fmt/build 零告警、`engine_gate`（23 members，errors=0/warnings=0）/`ui_gate`（686，0/0）通过、fixture 200 源 OK（b1=127）、schema v11 无迁移/无 `0012+`；
  - [x] 备份/恢复/诊断样例哈希未变、维护/诊断/清缓存/级联测试通过；干净 worktree UI 25 文件哈希 25/25 OK、提交范围 UI 零 diff、`app.slint=686`；
  - [x] G0-A 六维表逐项有证据引用与结论，无 P0/P1 未关闭项（`g0a_readiness_20261226` 复核结论 Go；剩余 P2 已列明；**用户 2026-12-26 确认“确认 go”与“UI WIP 不属于本任务”，G0-A = Go 已写入 G0-A 文档/JSON**）；
  - [x] `pre-e6-m5` tag 已打（原记录指向 `7b52ecd`，该对象不在当前仓库历史；2026-12-27 已补建 `pre-e6-m5` 指向 M5-0 冻结提交 `cf63f7e`，树中仍保留旧 `xy-rule/js/net/source`、`source_bridge` 与 `EngineBackend::Legacy`）；M5-5 需复验检出该 tag 可构建并按原 Legacy 路径运行。
- **退出**：G0-A 结论为 **Go** 且用户确认 → 进入 M5-2；若 **No-Go** → 立即停止 E6-M5，禁止进入 M5-2，执行 §7 No-Go 处理（1.0 回到 `XY-ADR-0012` 原路径：默认 `Legacy`、按 009 发布），并更新本计划/013/009/ADR-0015 状态。
- **回退**：本阶段无生产代码改动；No-Go 时仅回退计划状态与相关文档口径。

#### M5-2 应用层合并（`core` 剩余用例 + `feature` + `host` → `xy-reader-app`）

- **动作**：
  1. 新建 `crates/xy-reader-app`：迁入 `xy-reader-core` 剩余用例（reader 打开/设置/缓存/设置目标/词典用例等）、`xy-reader-feature`、`xy-reader-host` 的装配/路由器/状态机；吸收 `xy-domain` 被新基线仍使用的类型（其余旧类型归档）。
  2. 依赖约束：`xy-reader-app` **只依赖 `xy-reader-model`** 的模型/端口；组合根归壳层（`apps/reader-slice`，M5-6 改名）与平台启动装配；`xy-reader-app` 不依赖 `rule/js/net/source/store/text/local/render/platform` 实现 crate。
  3. 壳层改为依赖 `xy-reader-app` 并注入实现；`AsyncTasks` 4 线程、队列 256、16ms、`RequestGenerations` 9 槽（含 `reader_load`）与 `begin_*/finish_*`、`open_reading_async` 原样保留；不向工作线程传 `Window`/`Rc<RefCell<_>>`。
  4. 逐域迁测试与调用方，迁完一个域跑一次全量测试；`xy-reader-core/feature/host` 从 workspace members 移出并打归档 tag；同步更新 `XY-ARCH-005 §8.1`/`XY-ARCH-008` 名称映射（或在其对应阶段前的文档闸门完成）。
- **核查**：
  - [x] `cargo tree -p xy-reader-app` 显示内部依赖仅 `xy-reader-model`（无实现 crate、无旧 `xy-*`、无环）；实测 `m5_2_cargo_tree_app_20261226.txt`，`engine_gate` v1.2 G9 锁定；
  - [x] 各原 crate 单测全部迁移/通过，测试数不下降（对照 M5-0 快照）；根 workspace 测试全绿（**424 passed / 0 failed / 0 ignored**，101 test-result 目标；切片 **18 passed**）；
  - [x] `RequestGenerations` 仍为 9 槽（含 `reader_load`）且独立递增（`async_tasks.rs` 未改）；快速切章/重试/换源后打开丢弃过期结果、失败保留旧章旧进度由既有 Host/切片测试回归通过；
  - [x] `apps/reader-slice` 构建与 18 项测试通过（`cargo build` 0 warning）；`git diff --name-only 071050d..0a812bc -- apps/reader-slice/ui` 为空、`src/layout.rs` diff 为空；`app.slint=686`；`ui_gate` 通过（686，0/0）；
  - [x] `xy-reader-core`/`feature`/`host` 已移出 members（23→21）并有归档 tag `archive-e6-m5-2-core-feature-host`@`89eb312` 与迁移记录 `XY-IMPL-038`；无新增 schema/迁移（v11，无 `0012+`）；`engine_gate` v1.2 过渡规则通过（21 members，0/0）。
- **退出**：全勾选 + 用户确认；实施记录写入 `docs/engineering/`（`XY-IMPL-038` 起按序编号）。
- **回退**：回退本步骤的迁移提交（旧 crate 仍在 `pre-e6-m5` tag），重新跑全量测试；不影响 schema/UI。

#### M5-3 存储与平台收口（`xy-reader-store`、`platform` 去 `source_bridge`、`lifecycle` / `browser`）

- **动作**：
  1. 新建 `crates/xy-reader-store`：`xy-reader-data` + `xy-reader-platform` 的 `database/`、备份/恢复、`diagnostics.rs` 实现迁入（git mv 级）；数据库迁移序列与 SQL 内容不变（schema v11），`SqliteReaderStore`/`Repository` 对外语义保持；`SourceCache`/`CacheStore` 端口实现迁入新 store。
  2. `xy-reader-platform` 只保留系统能力（clock/theme/date/file? 以现状为准）与 `lifecycle.rs`、`browser/`：删除 `source_bridge/`（先将其中的真实词典/订阅代码按 M5-5 迁移路径抽出，见下）；`lifecycle.rs` 驱动 `AppScope` 启停/取消；`browser/` 只放接口与降级占位，不引入 WebView 依赖（L2 仍不做）。
  3. 词典真实执行器（旧 `xy-rule`+`xy-js`）与订阅真实抓取（旧 `xy-net::parse_feed`）从 `source_bridge` 移出并迁到新 `xy-reader-rule/js` 与新 `xy-reader-net`（若需分步，先在新 crate 完成实现与测试，旧实现暂由归档前薄适配承接，M5-5 删除旧 crate 时一并删除）。
  4. `xy-reader-data`、原 `xy-storage`（若仍被引用）与 platform 的 DB 旧名移出 members；更新 `XY-ARCH-009` 平台能力现状、`XY-ARCH-005 §4.2` 端口/§8.1 现状与 `XY-SPEC-003 §2.12` 现状段。
- **核查**：
  - [x] `xy-reader-store` 独立承接 DB/迁移/备份/诊断/缓存存储；schema 仍 v11、无 `0012+`；迁移序列与 SQL 逐文件一致；
  - [x] 备份导出/恢复、清缓存、删书级联、诊断报告与 M5-0 快照等价（差异有说明）；失败路径仍保留旧值、不写半条数据；
  - [x] `xy-reader-platform` 不再含 `source_bridge`、不依赖旧 `xy-*` 与 UI/业务用例；`lifecycle.rs` 启停/取消测试通过；`browser/` 无 WebView 依赖、无平台外 `cfg(target_os)`；
  - [x] 词典/订阅新实现测试通过（真实规则与 RSS/Atom/编码/错误语义对照旧行为；暂存差异登记并在 M5-5 关闭）；
  - [x] `xy-reader-app` 仍只依赖 `xy-reader-model`；壳层装配更新后构建/测试通过；`ui` 零 diff、`app.slint=686`、`ui_gate` 通过；
  - [x] 文档按 §6 更新并链接可解析；旧 crate/成员移出记录与 tag 完整。
- **退出**：全勾选 + 用户确认；`XY-IMPL` 记录与提交落库。
- **回退**：回退本步骤提交（保持 M5-2 状态）；不涉及 schema 变更，不需要数据回滚。

#### M5-4 文本/本地书/渲染迁移（`xy-reader-text/local/render`）

- **动作**：旧 `xy-text`/`xy-local`/`xy-render` 以 git mv 级迁入 `crates/xy-reader-text`、`crates/xy-reader-local`、`crates/xy-reader-render`；导入/类型改指 `xy-reader-model`（必要时经 `xy-reader-app` 端口）；文件采用迁移旧文件棘轮（不强制一次≤400，未增长即可，触拆分按 300/600）；旧 crate 移出 members 并归档 tag；同步 `XY-ARCH-007 §1` 业务域名称映射/目录落位与 `XY-SPEC-003` 相关说明（如涉及）。
- **核查**：
  - [x] 三个新 crate 编译通过，原单测全部迁移且通过（数量不下降）：根 workspace 106 目标 484 passed + `xy-reader-local` 15 passed；行为等价（git mv 级迁移与导入/类型路径调整，正文清洗/分段/编码、本地导入、排版/分页/滚动渲染测试随迁通过）；
  - [x] 不依赖旧 `xy-*`、无平台判断泄漏（除 `xy-reader-platform`）；无新增万能文件；迁移旧文件长度不增长（`engine_gate` v1.4 棘轮登记），新文件 ≤400 行；
  - [x] `xy-reader-app` 仍只依赖 `xy-reader-model`；`apps/reader-slice` `cargo check --tests` 通过；`ui` 零 diff；`app.slint=741`；`ui_gate` 通过；**切片全量 24 项测试（2 ignored 不变）已由 8 GiB 主机基于 `a1c8a89` 补跑通过**（`24 passed / 0 failed / 2 ignored`，证据 `docs/test/evidence/collab/20261227/remote-m5-4-slice-test.md`）；
  - [x] schema v11 无迁移；旧三 crate 移出 members 并归档 tag `archive-e6-m5-4-text-local-render`@`4581b51`，旧目录与 store `compat/` 已删除。
- **退出**：全勾选 + 用户确认。
- **回退**：回退该步骤提交并恢复旧 crate members 引用；无数据/UI 变化。

#### M5-5 旧引擎与 `Legacy` 退场（词典/订阅迁移已由 M5-3 完成）

> 现状更新（2026-12-27）：`xy-reader-rule::RealDictionaryExecutor` 与 `xy-reader-net::feed::RealFeedFetch` 已在 M5-3 迁入新 crate，`xy-reader-platform::source_bridge` 已删除，生产壳层已 Native-only；M5-5 剩余范围是关闭过渡差异、删除 app `test-support` 的 Legacy 适配、删除旧四件与无用旧 crate、归档与门禁清理。
>
> **M5-5 实施完成（2026-12-27，`task/m5-5-417d314`，基线 `417d314`，实现 `f98d456`，`XY-IMPL-056`，证据 `docs/test/evidence/collab/20261227/remote-m5-5.md`）**：`pre-e6-m5`@`cf63f7e` 回退演练通过（根/slice check 0、Legacy `source_bridge` 19 passed）；词典/订阅差异关闭（未解释差异 0）；删除 `EngineBackend::Legacy`、app `test-support/legacy_bridge` 与 11 个旧 `xy-*` crate，根 members 23→14，`engine_gate` 升 v1.5（旧 `xy-*` 边 0）；根 workspace 84 目标 396 passed / 0 failed（root 权限环境 1 项由 `nobody` 复验通过）、切片 24 passed / 2 ignored、`ui_gate` 741 0/0、UI/schema v11 零改动；fixture 私有语料与 Android NDK 属环境受限未执行；归档 tag `archive-e6-m5-5-old-engine`→`417d314`（已推送 tag）。

- **动作**：
  1. 复核关闭 M5-3 已迁移的词典/订阅与旧行为差异（查询结果、错误、超时/资源上限、无结果；RSS/Atom/编码/重定向/超时错误/空结果），补齐新旧对照证据；确认没有残留薄适配。
  2. 删除 `EngineBackend::Legacy` 与 app `test-support` 中所有 `LegacySourceDiscovery`/`LegacyChapterSource` 回退适配（`platform::source_bridge` 已于 M5-3 删除）；删除旧 `xy-rule/js/net/source`，以及已无新基线引用的旧 `xy-text/local/render/storage/domain/cli/reader`（逐个盘点确认后移出 members，并打归档 tag；旧 `apps/android` 不在 workspace，保持原位不动）。
  3. 全仓 grep 旧名引用清零（新基线、壳层、测试、门禁脚本、CI 配置；含历史注释中的“旧 source_bridge 未删”等误导描述）；更新 `XY-ENG-002` allowlist 旧边条目退场记录；准备 M5 前 tag 的回退演练说明。
- **核查**：
  - [x] 词典真实规则查询与订阅抓取测试全过（含新旧对照/真实样本/错误路径）；未解释差异为 0；
  - [x] `EngineBackend` 无 `Legacy` 变体；`platform::source_bridge` 与 app `test-support` Legacy 适配已清零；`crates/xy-rule/js/net/source` 与其余 7 个旧 crate 从 `Cargo.toml` members 移除并删目录（归档 tag `archive-e6-m5-5-old-engine`→`417d314`，已推送）；
  - [x] `cargo tree` 确认无任何新 crate/壳依赖旧 `xy-*`；`xy-reader-app` 默认只依赖 `xy-reader-model`；无环；`cfg(target_os)` 只在 `xy-reader-platform`；
  - [x] 根全量测试（84 目标 396 passed / 0 failed，root 权限 1 项由 `nobody` 复验通过）、切片 24 项（2 ignored 不变）、`ui_gate`（`app.slint=741`）、`engine_gate` v1.5（14 members 0/0）通过；schema v11 无迁移；fixture 200 源重算因缺本地私有语料属环境受限（清单 200 条完整、历史验收 OK）；
  - [x] 回退说明已验证：检出 `pre-e6-m5` tag 可构建并按原 `Legacy` 路径运行（根/slice check 0、Legacy `source_bridge` 19 passed）；当前分支无旧引擎残留。
- **退出**：全勾选 + 用户确认；**此步后不可运行时切回 Legacy，回退只能按 tag/上一发布版本整体回退**。
- **回退**：回退整套 E6-M5 至 `pre-e6-m5` tag（保留 M5 前 Legacy 路径），不得在已删旧引擎的分支上临时补回旧 crate；生产代码仅按合并提交回滚。

#### M5-6 壳改名、`xy-doctor`、门禁与 CI 扩写

- **动作**：
  1. 将旧切片壳目录改名为 `apps/reader-desktop`（目录/包名 `xingyue-reader-desktop`/二进制名与引用同步）；UI 文件仅随目录移动，内容保持等价：改名前 `git diff --name-only -- apps/reader-slice/ui` 为空；改名后 `diff -r` 对应 `ui/` 为空（允许路径引用变化）；`app.slint=741`。
  2. 新建 `apps/xy-doctor`：只读优先的环境/数据库 schema/迁移版本/缓存/书源/诊断命令；复用 `xy-reader-store`/`xy-reader-app` 公共能力，不新增 UI 页面、不写业务库。
  3. 扩写 `tools/engine_gate.py`：11 个目标 crate 白名单 + `apps/reader-desktop`/`apps/xy-doctor`；依赖矩阵（model 零内部；rule/js/net/store/text/local/render → model；source → model+rule；platform → model+net+store；app → model；壳层可依赖 app + 实现/平台）；禁止 `app` 依赖实现 crate；旧 `xy-*` 旧边为 0；平台外无 `cfg(target_os)`；新文件 ≤400 行、迁移旧文件棘轮、禁万能文件；旧 crate members 退场。`ui_gate.py` 路径切到 `apps/reader-desktop`；更新 `XY-ENG-002` 目标矩阵/allowlist 与 CI，真实运行。
  4. 同步 `XY-ARCH-007 §2.8`、`XY-ENG-001/002`、`XY-ARCH-005/008/009`、`XY-RUNBOOK-001`（构建/诊断/故障处置的新 app 名与 `xy-doctor`）。
- **核查**：
  - [x] 旧切片壳目录不存在，`apps/reader-desktop` 构建与 24 项测试通过（2 ignored 不变）；UI 49 文件哈希 49/49 一致、`diff -r` 为空、`layout.rs` 字节一致（证据 `docs/test/evidence/collab/20261227/remote-m5-6-ui-compare.txt`）；`app.slint=741`；`ui_gate.py` 通过（741，0/0）；
  - [x] `apps/xy-doctor` 构建/测试通过（根 workspace 成员，`cargo build/test -p xy-doctor`），7 项冒烟覆盖环境/DB schema/迁移/缓存/书源/诊断与只读保护；不改业务库（只读连接 `open_read_only`）、不新增 UI；
  - [x] `python3 tools/engine_gate.py` v1.6 errors=0（members=15，11 目标 crate + 2 壳，旧 `xy-*` 边 0）；CI 等价命令本机逐条执行留证（`remote-m5-6-ci-*.txt`；仓库无托管 CI，未声称 GitHub Actions 已运行）；`cargo metadata`/`cargo tree` 无环无旧依赖、app 仅依赖 model；
  - [x] `XY-ENG-002`、`XY-ENG-001`、`XY-ARCH-007 §2.8`、`XY-ARCH-005/008/009`、`XY-RUNBOOK-001` 更新并与实际命令/名称一致；
  - [x] 根测试 88 目标 403 passed / 0 failed（≥396，含 `xy-doctor` 7 项；root 权限环境 1 项由 `nobody` 复验通过）、桌面壳 24 passed / 2 ignored、三处 fmt/build 通过（桌面壳 Slint 基线 11 行告警如实记录）、fixture 200 源因无私有语料属环境受限未重算（清单 200 条完整、历史验收 OK）、schema v11 无 `0012+`。
- **退出**：全勾选 + 用户确认；门禁与 CI 实跑结果留档。
- **M5-6 实施完成（2026-12-27，`task/m5-6-8fe4252`，基线 `8fe4252`，`XY-IMPL-057`，证据 `docs/test/evidence/collab/20261227/remote-m5-6.md`）**：壳改名、`xy-doctor`、`engine_gate` v1.6、UI 哈希等价、CI 等价命令留证、文档同步均完成；遗留环境受限项为 fixture 私有语料、Android NDK、托管 CI 实跑与 root 权限测试复验；归档 tag 候选 `archive-e6-m5-6-shells`→`8fe4252`（未创建/未推送）。
- **回退**：回退本步骤提交（恢复旧切片壳目录名与旧 gate），M5-2～M5-5 结果保持。

#### M5-7 全量 R-1～R-7 复跑、G0-B 终验与 1.0 候选冻结

- **动作**：
  1. 在 E6-M5 完成后重新执行 `XY-PLAN-009` **R-1～R-7 全量**（不得只引用 M5 前结果）：R-1 真实外网书源验收集（M5 后 Native-only，记录与 M5 前对照）；R-2 稳定性/性能（长时/并发/缓存/备份/启动/内存/主线程耗时，含连接级取消与并发压测证据；Linux/CI 实跑，Windows/Android 未验证项如实登记）；R-3 安全隐私（Cookie 不落盘、`SourceFailure` 脱敏、诊断不含正文/Token、日志、JS 限制）；R-4 数据升级/恢复（备份/恢复/清缓存/删书级联/失败保留旧值）；R-5 新架构门禁与 CI（M5-6 实跑）；R-6 发布工程与合规（`NOTICE`、依赖许可、`XY-RUNBOOK-001`、Windows 构建/安装包/升级卸载回滚；平台不可验证时明确写阻塞并交 G0-B 判定）；R-7 功能验收（`XY-SPEC-004`、VS-16～VS-21、基准、留项清单）。
  2. 执行 M5 结构验收清单：11 crate + 2 壳白名单；`xy-reader-app` 只依赖 `xy-reader-model`；旧 `xy-*` 边 0、旧四件与 app `test-support` Legacy 归档 tag（`platform::source_bridge` 已在 M5-3 删除）；文件长度棘轮；`app.slint=741` 与 UI 等价；schema v11；备份/诊断等价；根/切片测试。
  3. 形成 `docs/test/evidence/engine-slice/e6-m5/` 下 G0-B 证据与《1.0 发布准入报告》（含 G0-A 与 G0-B 结论、六维表、阻塞项关闭/降级记录、未验证项与风险声明、发布/回滚方案）；按 §7 六维逐项判定并提交用户确认。
  4. 文档收口：`XY-PLAN-013 §14/§15` 追加“1.0 纳入 M5 实施结果”；`XY-PLAN-009 §6` 更新 R-1～R-7 结论；`XY-ARCH-005/008/009`、`XY-SPEC-003 §2.12`、`XY-ENG-001/002`、`XY-RUNBOOK-001` 更新为最终架构现状；总索引与 README 升版；`XY-PLAN-012` 登记 1.0 后待办（含 Android 新壳 `XY-PLAN-010`）。
- **核查**：
  - [ ] R-1～R-7 全部有结论且证据落盘（R-1 含真实外网 M5 后记录；R-2 含连接级取消与主线程/并发数据；R-6 含可复现安装包命令与结果或明确未验证阻塞）；
  - [ ] M5 结构验收：`engine_gate.py` errors=0（11 crate + 2 壳 + 旧边 0）、`cargo tree` 无环、旧 crate 全部移出并归档 tag、`ui_gate` 通过、`app.slint=741`、UI 等价、schema v11 无 `0012+`；
  - [ ] 根测试不低于 M5-6 后实际基线（M5-5 后为 396 passed，新测试只增不减）且全绿、切片 ≥24（2 ignored 不变）、fmt/build 通过、fixture 200 源 OK、`xy-doctor` 冒烟通过；
  - [ ] 备份/恢复/清缓存/删书级联、安全、Windows 构建/安装包（或明确阻塞）结论完整；无未关闭 P0/P1；
  - [ ] G0-B 六维表逐项有证据引用并给出 Go/No-Go；用户确认并记录日期；
  - [ ] 发布准入报告、G0-A/G0-B 证据、文档收口与总索引/README 版本一致，所有链接与路径可解析。
- **退出**：G0-B 为 **Go** 且用户确认 → 进入 E6 最终发布门并冻结 1.0 候选；G0-B 为 **No-Go** → 不得发布：修复后复验，或按 `pre-e6-m5` tag 整体回滚 E6-M5 分支并重评（不提供运行时 `Legacy` 切换）。
- **回退**：同 M5-5/M5-6 按 tag 整体回退；schema 未变无需回滚 DB。

### E6 最终发布门（G0-B 终验签署与 1.0 冻结；排在 E6-M5 之后）

- **动作**：复核 M5-7 的 G0-A/G0-B 证据与 R-1～R-7 结论（不重复执行已有有效证据，缺项补齐）；按 `XY-SPEC-004` 与 VS-16～VS-21 做发布前回归；确认 1.0 发布准入报告、阻塞项清零或用户批准降级、已知问题与发布说明；冻结 release candidate 与 tag；验证 `XY-RUNBOOK-001` 的桌面构建/安装/升级/卸载/回滚步骤；将 1.0 后待办移交 `XY-PLAN-012` 与 `XY-PLAN-010`；由用户确认 1.0 发布/冻结。
- **G0-B 六维判据（写入 1.0 发布准入报告）**：

| 维度 | Go（1.0 发布） | No-Go（不得发布；修复复验或整体回退） |
|---|---|---|
| 等价性 | S-3 无未解释差异；M5 后 R-1 真实外网 Native 通过；词典/订阅新旧对照无未解释差异 | 任一未解释差异、真实外网 R-1 失败或跳过未获书面豁免 |
| 性能 | M5 后 S-7 与主线程/并发数据不劣化或劣化在预算内且用户接受 | 超出预算且用户不接受 |
| 稳定性 | 无死锁/泄漏/panic；R-2 取消、长时、并发证据通过 | 出现死锁/泄漏/崩溃/数据竞争 |
| 数据与安全 | schema v11 无迁移；备份/恢复/清缓存/删书级联通过；Cookie 不落盘、诊断不含正文/Token；R-3 通过 | 任一数据/隐私回归或 P0 安全项未关闭 |
| 发布阻塞 | 无未关闭 P0/P1；R-6 Windows 构建/安装包与回滚可复现（未验证项有书面风险接受） | 有未关闭 P0/P1 或安装包不可复现且未获接受 |
| 结构/文档 | 11 crate + 2 壳、旧边 0、`engine_gate`/`ui_gate` 通过、文档/索引/README 与实际一致 | 结构验收未通过或关键文档与实现不一致 |

- **核查**：
  - [ ] G0-A 与 G0-B 结论、证据索引、用户确认日期齐全；
  - [ ] `XY-PLAN-009` R-1～R-7 全部有最终结论（含 M5 后复跑）；无未关闭 P0/P1；
  - [ ] `XY-SPEC-004` / VS-16～VS-21 回归通过；`app.slint=741`、`ui_gate` 通过；
  - [ ] 最终文档状态：`XY-ARCH-005 §4.2/§8.1`、`XY-ARCH-008/009`、`XY-SPEC-003 §2.12` 已写为 11 crate + 2 壳最终现状（无 `source_bridge`/旧引擎残留）；`XY-ENG-002` 与 `engine_gate.py` 一致；`XY-RUNBOOK-001` 可用；
  - [ ] `XY-PLAN-013 §14/§15`、`XY-PLAN-009 §6`、总索引、README 已同步；1.0 后待办（`XY-PLAN-012`、`XY-PLAN-010` Android 新壳）登记完成；
  - [ ] 1.0 发布准入报告、RC tag 与发布说明归档，可复现安装/回滚步骤。
- **退出**：E6 全勾选 + G0-B Go + 用户确认发布/冻结。
- **回退**：G0-B No-Go 时不发布；按 `pre-e6-m5` tag 整体回退 E6-M5 分支或修复复验；1.0 发布后回退使用上一发布版本（schema 未变可兼容读取）。

---

## 6. 文档与 ADR 闸门清单（E1 已完成项 + 补充 2 新增项）

> 冲突编号沿用 `XY-PLAN-013 §12.2`；E1 必须项已全部关闭（历史记录见下表前段）。**补充 2 新增的 M5 前置闸门**见表 6.2，在 `XY-PLAN-014` 补充 2 的 M5-0 提交中完成；其余目标文档按表中阶段在对应子阶段前完成。

### 6.1 E1–E5 原闸门（已关闭，历史状态）

| 编号 | 目标文档 | 动作（目标版本 / 节） | 阶段 | 当前状态 |
|---|---|---|---|---|
| 冲1 | `XY-ARCH-007` | E1 升 v1.3（5 引擎 crate 白名单）；补充 2 后由 **v2.0** 更新为 11 crate 目标白名单（见表 6.2） | E1（v1.3）；M5-0（v2.0） | v1.3 已完成；v2.0 已完成（2026-12-25） |
| 冲2 | `XY-ARCH-007`、`XY-ENG-002` | 两文写同一阈值：新文件 **≤400 行（门禁）**；存量五 crate 维持 **300 宜拆 / 600 评审**（棘轮）；迁移旧文件同样按棘轮（M5-0 在 ARCH-007 v2.0 写清） | E1；M5-0 补棘轮说明 | 已完成（E1；v2.0 已补） |
| 冲3 | `XY-ARCH-010 §4.3/§6`、`XY-ARCH-011 §1.1`、`XY-ADR-0013` | 统一为"4–6 个专用 OS 线程（默认 4）、每线程独占 1 Runtime 跨 job 复用、每 job 新建 Context（D3）、超限丢线程重建、64MB/3s"；`XY-ADR-0013` 记录并关闭 ARCH-010 §10 的 JS 选型未决 | E1 | 已完成（2026-12-25） |
| 冲4 | `XY-SPEC-003`、`XY-ARCH-010 §5.1/§5.2` | `XY-SPEC-003` 升 **v1.5**：`SourceErrorKind` 增 `Challenge`/`RateLimited`，同步 `SourceFailure`、`user_message()`、穷举 `match` 与 UI 文案常量；ARCH-010 §5.1 增两行、§5.2 拆分"连接重置→`Network`"与"TLS 握手重置→`Challenge`" | E1 文档；E4 代码/文案 | 已完成（2026-12-25） |
| 冲5 | `XY-ARCH-011` | 升 **v1.1**：§1.1 线程表、§1.3 "tokio 为 I/O 与调度执行器，CPU/JS 池有界独立；生命周期归 platform 驱动、app 装配"；§6.1 参考值随 D3 | E1 文档；E5 实现验证 | 已完成（E1；E5 验证见 `XY-IMPL-037`） |
| 冲6 | `XY-ENG-002` | E1 升 v1.1：依赖矩阵 5 引擎 crate、allowlist 增 `tokio`/`rquickjs 0.13`/`reqwest http2+brotli`/`fancy_regex`；E6-M5 的目标矩阵与旧边退出在 M5-6 扩写（见表 6.2） | E1；M5-6 扩写 | E1 已完成；目标矩阵待 M5-6 |
| 冲7 | `XY-ADR-0008`、`XY-SPEC-005`、`XY-ARCH-010 §9.6`、`XY-PLAN-011` | `XY-ADR-0008` 加注"实施时点与范围被 XY-PLAN-013/014 修订"；`XY-SPEC-005` 以 013 §5.1 为准；`XY-ARCH-010 §9.6` 指向 E2；`XY-PLAN-011` 标归档 | E1 | 已完成（2026-12-25） |
| 张1 | `XY-ARCH-010 §9/§10` | §9 阶段 2 按 013 M1–M5；§10 两项未决由 ADR-0012/0013 关闭 | E1 | 已完成（2026-12-25） |
| 张3 | `XY-ARCH-009`、`XY-ARCH-011 §8`、`XY-ARCH-010 §7` | 会话 CookieJar 仅内存、不落盘、不入备份/诊断；登录态凭证归 P-01，1.0 不开放 | E1 | 已完成（2026-12-25） |
| 张4 | `XY-SPEC-005` | 升版对齐 013 §5.1；`Put/Get` host 侧 job 作用域；运行期只保留 Host 级引擎切换（补充 2 后 M5-5 删除 Legacy，单 Native） | E1 | 已完成（2026-12-25） |
| 缺2 | `XY-COMPAT-001` | 升 **v0.5**：三套口径、L1/L2/L3 覆盖矩阵（1.0 后）、边界用例集、Rhino 范围；C 档 `java.webView*` 不属 1.0 | E1 | 已完成（2026-12-25） |
| 缺4 | `XY-ENG-001` | 增条：引擎 crate 用 `xy-reader-<capability>` 小写连字符、模块 `snake_case`、目录按 013 §4.4 | E1 | 已完成（2026-12-25） |
| 缺5 | `XY-IMPL-032`、E5 实施记录 | Reader 异步边界已由 `XY-IMPL-032` 实现（`RequestGenerations` 9 槽）；E5 做新引擎接入回归与注记 | E5 | 已完成（`XY-IMPL-032`/`037`） |
| 张2 | `XY-ARCH-010 §1.2`、`XY-ARCH-011 §8`、`XY-COMPAT-001 §3.6`、`XY-ADR-0014` | WebView 挑战回注只做 L2（按源 clearance、不做登录/验证码）；`XY-ADR-0014` 记录 L1/L2/L3 通道 | 1.0 后 | 后置（1.0 不做；`browser/` 只占位） |
| 缺1 | `XY-ARCH-009` | L2/L1 新行 1.0 后；现状段（网络/规则/JS）按 M5-3 更新为新引擎+store/platform 最终现状 | M5-3（现状）；1.0 后（新行） | 现状已完成（2026-12-26，`XY-IMPL-039`：ARCH-009 升 v1.1，含生命周期/browser 占位行与网络/规则/JS/订阅新引擎现状；L1 TLS 指纹档仍按 1.0 后） |
| 缺3 | `XY-SPEC-006/007` | E1 已加注"1.0 不改 schema，`concurrent_rate` 保持 INTEGER"；补充 2 将类型结论收口放 M5-0（只文档/映射，不迁移）；DB 类型迁移与 `subscriptions` TEXT 定论 1.0 后 | E1 注记；M5-0 结论 | 注记已完成；结论随补充 2 落库 |
| 名1/名2/名3/名4 | `XY-ARCH-008`、`XY-DESIGN-005/006`、`XY-ARCH-005 §8.1`、`XY-ADR-0011/0010`、`XY-SPEC-003 §2.12` | 名称与"Feature/Host→app"等称呼随 M5 一次替换：M5-2 改 ARCH-005 §8.1/ARCH-008 映射，M5-3 改 ARCH-009/SPEC-003 §2.12，M5-6 仅称呼同步 DESIGN（可选）；不改视觉/交互 | E6-M5（原 1.0 后，补充 2 提前） | M5-2 已完成（ARCH-005 §8.1、ARCH-008、SPEC-003 §2.12 应用层载体）；M5-3 已完成（ARCH-009 v1.1、ARCH-005 §4.2/§8.1、SPEC-003 §2.12、SPEC-006/007 现状登记，`XY-IMPL-039`）；M5-6 待做 |
| 关联 | `XY-ADR-0012`、`XY-ADR-0013` | 立项、JS 运行时模型已落库；`XY-ADR-0012` 部分条款由 `XY-ADR-0015` 修订（标注不 rewrite 正文） | E1；M5-0 标注 | 已完成（2026-12-25） |
| 关联 | `XY-PLAN-009` | 增补 1（衔接切片/G0）已落库；增补 2（M5 前置、G0-A/G0-B、R 项复跑）随补充 2 落库 | 本文落库时；M5-0 | 已完成（2026-12-25） |
| 关联 | `00-项目文档总索引.md`、`README.md` | 登记 `XY-PLAN-014`、`XY-ADR-0015`、`XY-ARCH-007 v2.0` 与 M5 前置状态 | 本文落库时；M5-0 | 已完成（2026-12-25） |

### 6.2 补充 2 新增闸门（M5 前置，按阶段执行）

| 编号 | 目标文档 / 产物 | 动作（目标版本 / 节） | 阶段 | 当前状态 |
|---|---|---|---|---|
| M5-0-a | `XY-ADR-0015`、`XY-ADR-0000 v1.5`、`XY-ADR-0012` 修订提示 | 新建 ADR-0015（1.0 纳入 M5 与 G0-A/G0-B）；ADR-0000 升 v1.5 并归档 v1.4；ADR-0012 状态/修订记录注明部分修订，正文不改写 | M5-0 | 已完成（2026-12-25） |
| M5-0-b | `XY-PLAN-013`、`XY-PLAN-014`、`XY-PLAN-009` | 013 升补充 4（M5 前置与 1.0 范围）；014 升补充 2（E6-M5、双门、范围/闸门/验收/状态）；009 升增补 2（R-1～R-7 在 M5 后全量复跑、G0-A/G0-B） | M5-0 | 已完成（2026-12-25） |
| M5-0-c | `XY-ARCH-007 v2.0` | 升 v2.0：11 目标 crate + 2 壳白名单、§2.8 目标落位/依赖/旧 crate 退场、迁移旧文件长度棘轮、§5 P4（E6-M5 M5-0～M5-7）、§6 检查；归档 v1.3 | M5-0 | 已完成（2026-12-25） |
| M5-0-d | `XY-SPEC-006/007` | 记 `concurrent_rate` 类型结论（保留 v11、现有映射/解析边界；不迁移），不新增 `0012+` | M5-0 | 已完成（2026-12-25；SPEC-006 补充 / SPEC-007 补充） |
| M5-0-e | `docs/test/evidence/engine-slice/e6-m5/m5_baseline_snapshot_20261225.md` | 冻结测试/切片/门禁/UI 哈希/schema/备份恢复诊断/fixture/cargo tree 快照与旧 crate 引用盘点清单 | M5-0 | 已完成（2026-12-25；含盘点/依赖树/UI 哈希/备份样例 5 个附件） |
| M5-0-f | §6.2.1（本文） | 为 M5-2～M5-7/E6 排出文档更新清单、阶段责任角色与核查命令 | M5-0 | 已完成（2026-12-25） |
| M5-2-a | `XY-ARCH-008`、`XY-ARCH-005 §8.1`、`XY-SPEC-003 §2.12`（应用层部分） | crate 名称/依赖箭头：`feature+host → app`、`core → model+app`；`xy-reader-app` 只依赖 `xy-reader-model`；不改 UI 原则/页面 | M5-2 前/中 | 已完成（2026-12-26，`XY-IMPL-038`；ARCH-005 §8.1、ARCH-008 名称/依赖映射、SPEC-003 §2.12/§2.13 应用层载体已同步） |
| M5-3-a | `XY-ARCH-009 v1.1`（或新版本）、`XY-ARCH-005 §4.2/§8.1`、`XY-SPEC-003` | 平台现状：去 `source_bridge`、加 `lifecycle.rs`、`browser/` 接口占位；网络/规则/JS 行改为新引擎最终现状；契约若涉及 crate 路径同步升版 | M5-3 | 已完成（2026-12-26，`XY-IMPL-039`；ARCH-009 v1.1（文件名沿用 v1.0 保链接）、ARCH-005 §4.2/§8.1、SPEC-003 §2.12/变更记录、SPEC-006/007 现状登记、ARCH-007 §2.8 现状） |
| M5-6-a | `XY-ENG-001`、`XY-ENG-002` | 目标 11 crate 依赖矩阵与 allowlist（`app` 只依赖 `model`；旧 `xy-*` 边为 0；旧 crate 退场；迁移旧文件棘轮；门禁脚本/CI 命令）；命名规范补 `apps/reader-desktop`/`apps/xy-doctor` | M5-6 | 待做 |
| M5-6-b | `XY-RUNBOOK-001`、`XY-ARCH-007 §2.8` | 构建/安装/升级/卸载/回滚/诊断命令改为 `apps/reader-desktop`、`apps/xy-doctor`；ARCH-007 校验目标白名单实际落地 | M5-6 | 待做 |
| M5-7/E6 | `XY-PLAN-013 §14/§15`、`XY-PLAN-009 §6`、`XY-PLAN-012`、总索引、README | 写入 1.0 纳入 M5 的实施结果、R-1～R-7 最终结论、1.0 后待办（含 Android 新壳 `XY-PLAN-010`）；索引/README 最终状态与版本 | M5-7/E6 | 待做 |

### 6.2.1 M5 后续文档更新责任与核查命令（M5-0 排期）

| 阶段 | 目标文档（动作） | 阶段责任角色 | 退出前核查命令 / 证据 |
|---|---|---|---|
| M5-2 应用层合并 | `XY-ARCH-008`（依赖箭头 `feature+host → app`、`core → model+app`）；`XY-ARCH-005 §8.1`、`XY-SPEC-003 §2.12`（应用层 crate 名称） | M5 实施负责人（MainAgent）执行，用户确认 | `cargo test --workspace`；`cargo tree -p xy-reader-app --edges normal`（内部仅 `xy-reader-model`）；`python3 tools/engine_gate.py`；`python3 tools/ui_gate.py`；`git diff --name-only -- apps/reader-slice/ui` 为空；写 `XY-IMPL-038` |
| M5-3 存储/平台收口 | `XY-ARCH-009`（升 v1.1 或新版本：去 `source_bridge`、加 `lifecycle.rs`/`browser/` 接口占位、网络/规则/JS 改新引擎现状）；`XY-ARCH-005 §4.2/§8.1`、`XY-SPEC-003`、`XY-SPEC-006/007`（现状登记） | 同上 | schema v11/无 `0012+` 断言；`cargo tree -p xy-reader-platform --edges normal` 无旧 `xy-*`；备份/恢复/诊断样例对比；写 `XY-IMPL-039` |
| M5-4 文本/本地/渲染 | `XY-ARCH-007 §2.8`（目标落位核对）；`XY-ARCH-009`/`XY-ARCH-005` 相关现状行（如触发） | 同上 | `python3 tools/engine_gate.py`；`cargo test --workspace`；`xy-reader-platform` 不再依赖旧 `xy-text`/`xy-local`；写 `XY-IMPL-055`（已完成 `b8b163a`，证据 `m5_4_*`；切片全量测试 24 passed / 2 ignored 已通过 `7fd2c3c`） |
| M5-5 旧引擎退场 | `XY-ARCH-010`、`XY-ENG-002`（旧边清零、allowlist/依赖矩阵过渡说明）、`XY-SPEC-003`、`XY-SPEC-005`、`XY-COMPAT-001`、`XY-ADR-0008/0012/0015`（完成注记）、`XY-PLAN-014` | 同上 | `git grep -nE 'xy-(domain\|storage\|net\|rule\|js\|source\|cli\|text\|local\|render)([^A-Za-z0-9_-]\|$)' -- crates apps` 无有效依赖；`cargo tree --workspace` 无旧 crate；`EngineBackend::Legacy`/app `test-support` Legacy 检索无生产命中（`platform::source_bridge` 已于 M5-3 删除）；写 `XY-IMPL-056` |
| M5-6 壳改名与门禁 | `XY-ENG-001`（命名/目标 11 crate）、`XY-ENG-002`（11 crate + 2 壳矩阵/allowlist/CI）、`XY-RUNBOOK-001`（`apps/reader-desktop`/`apps/xy-doctor` 命令）、`XY-ARCH-007 §2.8`（目标落位核对） | 同上 | 扩写后 `python3 tools/engine_gate.py`（11 crate + 2 壳，errors=0）；`python3 tools/ui_gate.py`（`app.slint=741`）；`cargo test --workspace` 与切片测试；`apps/xy-doctor` 自检命令；写 `XY-IMPL-057` |
| M5-7 / E6 发布 | `XY-PLAN-013 §14/§15`、`XY-PLAN-009 §6`（R-1～R-7 最终结论）、`XY-PLAN-012`（1.0 后待办）、总索引、README（最终状态/版本） | 同上 + 用户 Go/No-Go 确认 | R-1～R-7 全量复跑证据（M5-1 与 M5-7 两段）+ G0-B 六维表；`tools/engine_fixture.py --check`；根/切片全量；schema v11；写 E6 结论与 1.0 冻结记录 |

> 以上阶段责任角色默认由 M5 实施负责人（MainAgent）执行，阶段退出与 G0-A/G0-B 结论须经用户确认；核查命令在仓库根执行，切片命令在 `apps/reader-slice`（M5-6 后 `apps/reader-desktop`）执行。

---

## 7. 与 `XY-PLAN-009`（1.0 发布收口）及 G0-A/G0-B 的衔接

| 009 任务 | 与 1.0 切片 + E6-M5 的关系 | 执行要求 |
|---|---|---|
| R-1 真实书源验收集 | **两段共用、不可替代**：G0-A 前真实外网 Native/Legacy 对照；M5-5 删除旧引擎后 M5-7 全量复跑 Native-only | M5-1 执行真实公网 R-1（不得以进程内模拟传输替代；不可用按 No-Go 或用户书面豁免处理）；E5 结果只作历史参考；M5-7 复跑并保留 M5 前/后两份证据；R-1 验收集与 200 源夹具对齐 |
| R-2 稳定性与性能 | E5 子集（本地回环）已归档；M5-1 做 Native-only 基线；M5-7 做 M5 后全量（连接级取消、长时、并发、主线程耗时/内存、启动、缓存/备份） | E5/S-7 为子集不作完整 R-2；连接级取消与主线程耗时/并发压测在 M5-1 基线并纳入 R-2；Windows/Android 真机未验证项如实登记 |
| R-3 安全与隐私 | 新 net 内存 CookieJar、`SourceFailure` 脱敏、`user_message()` 不暴露片段/规则/请求；词典/订阅已在 M5-3 迁新实现，M5-5 复核过渡差异，M5-7 汇总安全检查 | E4 单测 + 审查；M5-7 汇总安全检查；诊断导出不含正文/Token |
| R-4 数据升级与恢复 | 1.0 全程 schema v11、无 `0012+` 迁移；M5-3 store 迁移保持 DB 迁移序列/备份/诊断等价 | M5-0 快照；M5-3 迁移等价回归；M5-7 跑备份恢复/清缓存/删书级联回归 |
| R-5 架构门禁与 CI | 当前 `tools/engine_gate.py` 已接入（22 members，9 个引擎 crate：`model/text/local/render/rule/js/net/source/store`，v1.4）；M5-6 扩写为 11 目标 crate + 2 壳矩阵并 CI 实跑 | M5-6 `engine_gate` errors=0、旧 `xy-*` 边 0；与 009 R-5 同批核对 |
| R-6 发布工程与合规 | 新 app 名 `apps/reader-desktop`/`apps/xy-doctor`；依赖许可写入 `NOTICE`；`XY-RUNBOOK-001` 更新 | M5-6 文档/命令更新；M5-7/E6 做 Windows 构建/安装/升级/卸载/回滚验证并记录环境；不可验证项须明确列为阻塞或获用户书面风险接受 |
| R-7 功能验收与发布准入 | 设置 **G0-A**（M5 前）与 **G0-B**（M5 后）两道结论；G0-B 纳入发布准入报告 | 判据见 §5 E6 表与下方双门说明；任一不达标按 No-Go 处理 |

**双门说明（已同步 `XY-PLAN-009（增补 2）`、`XY-ADR-0015`）**：

- **G0-A（前置准入，M5-1）**：六维（等价性/性能/稳定性/数据与安全/发布阻塞/文档）+ 真实外网 R-1 + Native-only 基线 + M5-0 快照；**Go 才能进入 M5-2～M5-7 的破坏性步骤**。No-Go → 停止 E6-M5，回到 `XY-ADR-0012` 原路径：1.0 以 `Legacy` 发布、按 009 照常收口，M5 延后另立项。
- **G0-B（终验，M5-7/E6）**：M5 后重新执行 R-1～R-7 全量 + M5 结构验收 + 备份恢复/清缓存/删书级联/安全 + Windows 构建/安装包（或明确阻塞）+ 文档收口；Go → 冻结并发布 1.0。No-Go → 不得发布，修复复验，或按 `pre-e6-m5` tag 整体回滚 E6-M5 分支后重评；此时**不再提供运行时切回 `Legacy`**。
- **1.0 功能范围冻结**：沿用 `XY-SPEC-004` + VS-21 现状，不因切片/M5 新增任何页面/功能/表；UI 视觉/交互不变；schema 保持 v11。
- **不绑定/不可回退边界**：G0-A Go 后 1.0 必须包含 M5，不允许 G0-B 失败时静默退回“1.0 带 Legacy 发布”；G0-B 失败只能修复或整体回退该分支后重评（用户接受）。

---

## 8. 风险、回退与止损

| 风险 | 影响 | 处理 |
|---|---|---|
| 真实外网不可用/站点反复改版，G0-A 无法取得真实 R-1 | M5 不能启动、1.0 延期 | G0-A 设真实外网必过项；固定真实站点冒烟样本 + 失败分类；不可用如实判 No-Go 并停止 E6-M5（回到原 `Legacy` 发布路径），除非用户书面豁免并接受无外网验证 |
| M5 改动面广导致 1.0 延期 | 发布推迟 | 用户已接受（`XY-ADR-0015`）；功能范围/UI/schema 冻结，不借 M5 加功能；按 M5-0～M5-7 子阶段推进，每步单独提交、可回退 |
| 删除旧引擎后词典/订阅/备份/诊断回归，且无运行时回退 | 功能回归、数据风险 | 词典/订阅先迁移并对照测试再删除（M5-5）；store 迁移逐文件等价 + M5-0 快照对比（M5-3）；schema 不变 + `pre-e6-m5` tag；G0-B 前修复复验，失败按 tag 整体回退 |
| 应用层合并破坏 Reader 异步边界/UI 主线程阻塞 | 阅读卡顿、R-2 不达标 | M5-2 保留 `RequestGenerations` 9 槽与 `begin_*/finish_*`；每域迁移后跑测试；M5-7 纳入 R-2 连接级取消/主线程/并发证据 |
| 壳改名或 UI 路径同步误触视觉/交互 | 违反 UI 零改动 | M5-6 只做目录/包名/引用与门禁路径；改名前 `git diff --name-only -- apps/reader-slice/ui` 为空，改名后 `ui/` 内容 diff 为空；`app.slint=741`、`ui_gate` 通过 |
| 旧 crate 残留/旧依赖边未清零 | 双引擎残留、门禁虚过 | M5-0 盘点清单；M5-5 grep/`cargo tree` 清零并逐个移出 members + 归档 tag；M5-6 `engine_gate` 目标矩阵检查旧边为 0；`xy-reader-app` 只依赖 `xy-reader-model` |
| M5 过程中被要求改 schema/新增功能 | 范围膨胀、回退困难 | K3/K4 写死：schema v11、无 `0012+`、不改 UI；`concurrent_rate` 只在 M5-0 落文档结论；确需变更须用户另行批准并单独立项 |
| Windows/Android 平台验证不足 | 发布证据不完整 | R-2/R-6 如实记录 Linux/CI 实跑与未验证平台；G0-B 前无法完成 Windows 安装包/回滚验证时列为阻塞或获用户书面风险接受；Android 新壳/真机验收仍归 `XY-PLAN-010`，不混入 1.0 证据 |
| S-3 差分/性能出现未解释差异 | E2 已关闭，但 M5 结构迁移可能引入新差异 | M5 每步全量测试 + 词典/订阅对照 + M5-7 S-7/R-1 复测；新差异逐条归因，unexplained 不为 0 不得 G0-B Go |
| 新引擎引入新依赖/平台判断 | 架构漂移 | `engine_gate.py` 与 `XY-ENG-002` allowlist 带复审；平台外禁 `cfg(target_os)`；`browser/` 不引 WebView 依赖 |

---

## 9. 与 `XY-PLAN-013` 的口径差异（补充 2 后已同步进 013 补充 4）

| 项 | 013 原口径 | 本计划（补充 2：M5 前置） | 差异说明 |
|---|---|---|---|
| 迁移范围 | M0–M5 五步全量 | E1–E5（M0–M4 子集，已完成）+ E6-M5（M5-0～M5-7）+ E6 最终发布门 | 无范围差异；013 M5 全部纳入 1.0 |
| 替换即删旧 | 每个替代 crate 验收后即移出 members | 旧四件与 app `test-support` Legacy 到 M5-5 删除（G0-A Go 后；`platform::source_bridge` 已在 M5-3 删除）；`core/feature/host` 在 M5-2 后归档，`data` 在 M5-3 后归档，`text/local/render` 在 M5-4 后归档；均打归档 tag | 仅时点后移到 M5-5 前集中退场（避免词典/订阅在迁移前断供），仍全部在 1.0 内完成 |
| Spike 门槛 | S-1～S-7 全须结论 | 必须：S-1/S-2（E1）、S-3/S-4（E2）、S-5a（E4）、S-7 子集（E5）；真实外网 R-1 与 Native-only S-7 在 M5-1（G0-A）；**后置**：S-5b（`wreq`）、S-6（WebView）与完整 S-7 的真实/平台扩展在 M5-7/R-2 复查 | S-5b/S-6 仍 1.0 后；S-7 完整项纳入 M5-7 |
| 文档修订范围 | `XY-ARCH-007` 直接升 v2.0 重写 11 crate | E1 先升 v1.3（5 引擎 crate）；补充 2 已在 M5-0 升 v2.0（11 crate + 2 壳 + §2.8 + P4）；其余按 M5-2/M5-3/M5-6 更新 | 现无差异 |
| `concurrentRate` | M3 前定论 DB 类型 | M5-0 落文档/映射结论，不改 schema（仍 v11、INTEGER 保持现状）；DB 类型迁移 1.0 后另立项 | 类型结论在 1.0 内收口，迁移不在 1.0 |
| Android 边界 | 目标含 `apps/reader-android` | 1.0 交付 `apps/reader-desktop` + `apps/xy-doctor`；`apps/reader-android` 真机壳与新基线验收仍归 `XY-PLAN-010`，不因 M5 前置进入 1.0 | 已向用户说明并在整体确认中接受；E6-M5 不创建 Android 新壳 |
| 启动/进入条件 | §11 四条 | E1 已满足；E6-M5 进入需 M5-0 完成 + G0-A Go（M5-2 起）；G0-A No-Go 则停止 M5 并回原路径 | 新增 G0-A/G0-B 双门（ADR-0015） |

- 除上述差异外，D1–D4、目标 crate 职责/依赖方向、JS/网络/调度/存储/失败语义、`§12.2` 的合类结论全部沿用 013；若本计划与 013 冲突，以 013（补充 4）为准并回改本文。

---

## 10. 统一验收命令与各阶段门禁

| 闸门 | 命令 / 方法 | 基线期望 | 何时执行 |
|---|---|---|---|
| 根 workspace 测试 | `cargo test --workspace` | 2026-12-27 M5-4 后当前 **484 passed / 0 failed**（106 测试目标，`--exclude xy-reader-local`；`xy-reader-local` 独立 15 passed）；E6-M5 迁移/合并后有效测试数不减少（对照 M5-0 快照，测试目标数可因 crate 合并变化并需登记） | E1–E6 每阶段退出前 |
| 切片测试 | `cd apps/reader-desktop && cargo test` | 当前基线 24 passed / 2 ignored，只增不减 | E1–E6 每阶段退出前 |
| 切片构建 | `cd apps/reader-desktop && cargo build` | 零告警 | E1–E6 每阶段退出前 |
| 格式化 | 根 workspace 与切片目录 `cargo fmt --check` | 通过 | E1–E6 每阶段退出前 |
| UI 门禁 | `python3 tools/ui_gate.py`（M5-6 更新路径） | 通过；`app.slint=741`（上限 760；M5 入口复核 UI 哈希） | E1–E6 每阶段退出前 |
| 引擎门禁 | `python3 tools/engine_gate.py` | 当前：v1.4 errors=0（22 members，9 个引擎 crate：`model/text/local/render/rule/js/net/source/store`）；M5-6 目标：11 目标 crate + 2 壳白名单、`app` 只依赖 `model`、旧 `xy-*` 边 0、平台外无 `cfg(target_os)`、新文件 ≤400 行与迁移旧文件棘轮 | E1 起每阶段退出前 |
| UI 零改动 | `git diff --name-only -- apps/reader-desktop/ui`（M5-6 改名前为 `apps/reader-slice/ui`，改名前后内容 diff 为空） | 必须为空（M5-6 仅目录改名且内容等价） | E2–M5-7 每阶段退出前 |
| DB 零改动 | 检查 `crates/*/src/database/migrations/`（及 `xy-reader-store` 迁移目录）无 `0012+` 文件；schema 版本断言 | 仍 v11 | E2–E6 |
| 差分/基准 | S-3 差分报告、bench 输出、M5-1/M5-7 S-7 与 R-1 | 无未解释差异；不劣于旧引擎/基线 | E2、E4、E5、M5-1、M5-7 |
| 旧 crate 清零（M5） | `cargo tree -p xy-reader-app` / grep 旧 crate 名 / `Cargo.toml` members 对照 | `app` 内部依赖仅 `model`；旧 `xy-rule/js/net/source` 等无引用；旧边 0 | M5-2～M5-7 |
| 数据等价（M5） | 备份导出/恢复、清缓存、删书级联、诊断报告对比 M5-0 快照 | 等价（差异有说明）；失败保留旧值 | M5-3、M5-7 |
| 医生工具（M5） | `apps/xy-doctor` 冒烟（环境/DB schema/缓存/书源/诊断） | 通过；只读优先、不改库 | M5-6、M5-7 |
| 真实外网 R-1 | 真实公网站点验收集（M5-1 G0-A；M5-7 G0-B 复跑） | Native 全链路通过；跳过项有原因与统计；不可用→No-Go/书面豁免 | M5-1、M5-7 |
| 发布包/手册 | `XY-RUNBOOK-001` Windows 构建/安装/升级/卸载/回滚 | 可复现；不可验证项如实列为阻塞/风险接受 | M5-7、E6 |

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

**核查门槛（补充 1 时点）**：以上 8 项全部通过后才算当时的"落库完成"；未通过项不得标记完成。

### 11.1 补充 2 落库核查记录（2026-12-25，M5 前置）

| # | 核查项 | 方法 | 结果 |
|---|---|---|---|
| 1 | ADR：新建 `XY-ADR-0015`；`XY-ADR-0000` 升 v1.5 并登记 0015/标注 0012 部分修订（v1.4 归档）；`XY-ADR-0012` 只加修订提示与修订记录、正文不改写（符合 ADR-0000 §1.5） | 文件存在性、版本号、索引行与归档副本核对 | 通过（见 M5-0 检查） |
| 2 | 计划：`XY-PLAN-014` 补充 2 新增 E6-M5（M5-0～M5-7）、G0-A/G0-B、K1–K7、§3/§6/§7/§8/§9/§10/§12/§13 同步；`XY-PLAN-013` 补充 4（头部/§4.1.5/§10.2/M5/§11.1/§12/§14/§15）；`XY-PLAN-009` 增补 2（头部/非目标/前置/R 项/G0/风险/复核/变更） | 逐节文本对照与 grep 语义检查 | 通过 |
| 3 | 规范：`XY-ARCH-007` 升 v2.0（11 crate + 2 壳白名单、§2.8 目标落位与依赖、旧 crate 退场、迁移旧文件棘轮、§5 P4、§6 检查）并归档 v1.3；其余目标文档同步 M5 时点/关联版本注记：`ARCH-010`、`ENG-001`、`ENG-002`、`SPEC-003`、`SPEC-005`、`COMPAT-001`、`ADR-0008`（只改时点口径/目标白名单注记，不改契约/UI）；`ARCH-008/005/009/RUNBOOK` 按 §6.2 留对应阶段 | 核对版本号、目录/归档与 §6.2 行 | 通过（`ARCH-007 v2.0` 清理 §2.3/§4.1 旧口径；其余规范无“M5 留 1.0 后”现行正文口径） |
| 4 | 索引与 README：总索引与 README 同步新状态、版本号、`XY-ADR-0015`、`XY-ARCH-007 v2.0`、`XY-ADR-0000 v1.5`、M5 前置说明与链接；旧链接无失效 | 脚本检查链接与版本号一致性 | 通过（见总索引 v4.56 / README 同步） |
| 5 | 语义一致性：1.0 = M0–M5；E0–E5 已完成、待进入 E6-M5（M5-0/G0-A）；G0-A No-Go 回原计划、G0-B No-Go 不发布且无运行时 Legacy；schema v11、`app.slint=686`、不新增页面/表、Android 留 PLAN-010 | 跨 ADR/013/014/009/ARCH-007 检索确认无“M5 后置到 1.0 后”残留（历史归档除外） | 通过（旧文档按阶段注记或归档） |
| 6 | 表格列数：本轮改动全部 Markdown 表格按未转义 `\|` 计数一致；引用路径（`docs/`、`tools/`、`crates/`、`apps/`）存在性检查，计划产物（`apps/reader-desktop`、`apps/xy-doctor`、`xy-reader-store` 等）标明 M5 新建 | Python 脚本逐表/逐路径核对 | 通过（详见提交前脚本输出） |
| 7 | 工作区：无生产代码/UI 改动（`git diff --name-only` 仅文档）；未跟踪 `docs/design/ui-prototype-paper-ink-v2-win.html` 未纳入；文档按主题提交 | `git status --short` / `git diff --stat` | 通过 |

**核查门槛（补充 2）**：以上 7 项全部通过后 `XY-PLAN-014` 补充 2 才算落库完成；未通过项不得标记完成。

---

## 12. 启动记录与当前状态

| 项目 | 内容 |
|---|---|
| 当前状态 | **M5-6 壳改名、`xy-doctor`、门禁与 CI 扩写已完成（2026-12-27，`task/m5-6-8fe4252`，基线 `8fe4252`，`XY-IMPL-057`，证据 `docs/test/evidence/collab/20261227/remote-m5-6.md`；M5-7/E6 与 G0-B 未开始）**。M5-5 旧引擎与 Legacy 退场已完成（`f98d456`，`XY-IMPL-056`，已合入 `main abb950b`）。以下为 E0–E5 已完成并提交；E6-M5 已完成 M5-0 文档/基线冻结（2026-12-25）、M5-1 实测与 G0-A 确认（2026-12-26，HEAD `91f7596`，干净 worktree：Native R-1 全链路通过、Legacy 对照已记录、Native-only S-7 重跑无劣化、根 424 / 切片 18 / fmt / `engine_gate` / `ui_gate` / fixture 200 / schema v11 / UI 哈希全部通过；G0-A 复核六维全部 Pass，**用户已确认 Go**、UI WIP 不属于本任务）；**M5-2 已完成（2026-12-26，`0a812bc`，`XY-IMPL-038`）；M5-3 已完成（2026-12-26，HEAD `ea8ac8b`（实现 `618605f` + 文档与验收回填），`XY-IMPL-039`）；M5-4 已实现并提交（2026-12-27，`b8b163a`，`XY-IMPL-055`；根 484 + local 15、`engine_gate` v1.4 22 members 9 引擎 crate 0/0、Android 11 核心 crate check 通过、UI/`layout.rs` 零 diff、schema v11；切片 `cargo check --tests` 通过，8 GiB 主机基于 `a1c8a89` 补跑全量 `24 passed / 2 ignored` 通过）**；2026-12-25 用户确认将 013 M5 前置到 1.0 前（`XY-ADR-0015`）；原 E6 未开始（必须等 E6-M5 与 G0-B）；E2 已落 `xy-reader-model` 拆分与 `xy-reader-rule`，E3 已落 `xy-reader-js`（21 个源文件、最大 294 行、默认 4 / 1–6 worker、每 job 新 Context），E4 已落 `xy-reader-net`（13 个源文件、最大 303 行、异步 reqwest H2+br、内存 Cookie、挑战三分类、`HttpFetcher` 同步端口、Host 切换，S-5a 证据），E5 已落 `xy-reader-source`（23 源文件、最大 378 行、编译缓存/五段管线/调度/CPU/阻塞池/健康度/合批/`SourceCache` 端口）与 Host `EngineBackend` 默认 `Native` + `Legacy` 回退、R-1/E5 回归与 S-7 子集，见 `XY-IMPL-034`/`035`/`036`/`037` |
| 启动确认 | **2026-12-25 用户确认“启动”**（E0 第 1 项）：按本计划 E0–E6 执行 1.0 前引擎切片；1.0 范围冻结为 `XY-SPEC-004` + VS-21 现状；G0 判据与 No-Go 预案按 §7（已写入 `XY-PLAN-009` R-7）；`XY-PLAN-009` R-1 验收集随 E0 启动 |
| 下一步（补充 2） | **M5-6 已完成（2026-12-27，`task/m5-6-8fe4252`，`XY-IMPL-057`，`remote-m5-6.md`；归档 tag 候选 `archive-e6-m5-6-shells`→`8fe4252` 未创建/未推送；下一步 M5-7 全量 R-1～R-7 复跑、G0-B 终验与 1.0 候选冻结）**；M5-5 已完成（`f98d456`，`XY-IMPL-056`，已合入 `main abb950b`）。历史 M5-4 状态：M5-4 已完成并验证（2026-12-27，`b8b163a`，`XY-IMPL-055`）：旧 `xy-text/local/render` → `xy-reader-text/local/render`，store `compat-ports` 删除；根 484 + local 15、`engine_gate` v1.4 0/0、Android 11 核心 crate check、UI/schema 零改动通过；切片 `cargo check --tests` 通过，8 GiB 主机基于 `a1c8a89` 补跑全量 `24 passed / 2 ignored` 通过并已合入 `7fd2c3c`。并行 `XY-PLAN-015` Phase 0–8 与旧兼容排版生产回退路径清理已完成并提交（2026-12-27，`dfb7c46`/`332ebb4`/`d8f9316`，根 484 / `app.slint=741`；仅人工 UI 验收与计划关闭待确认）。用户已确认进入 M5-5（2026-12-27；旧四件与 app `test-support` 的 `Legacy` 退场；`platform::source_bridge` 已于 M5-3 删除）；依赖治理另行轻量处理**。M5 步骤见 §5 E6-M5 |
| M5 前置确认（2026-12-25） | 用户确认“把 `XY-PLAN-013` M5 前置到 1.0 前（第二项方案）”，并接受 1.0 延期与最终删除运行时 `Legacy` 回退；确认后核查文档并落库：新建 `XY-ADR-0015`，`XY-ADR-0000` 升 v1.5，`XY-ADR-0012` 加修订提示；`XY-PLAN-013` 补充 4、`XY-PLAN-014` 补充 2、`XY-PLAN-009` 增补 2、`XY-ARCH-007 v2.0`、总索引与 README 同步；Android 新壳仍留 `XY-PLAN-010` |
| E1 完成（2026-12-25） | 文档闸门：`XY-ADR-0012`/`0013` 新建；`XY-ARCH-007 v1.3`、`XY-ARCH-010 v1.1`、`XY-ARCH-011 v1.1`、`XY-ENG-001/002 v1.1`、`XY-SPEC-003 v1.5`、`XY-SPEC-005 v0.2`、`XY-COMPAT-001 v0.5`、`XY-ARCH-009`/`XY-SPEC-006/007` 补注、`XY-ADR-0008` 加注、`XY-PLAN-011` 归档；夹具 `docs/compat/engine-slice-200/manifest.json`（200/4458，seed 20261225）；基准 `tools/engine-bench` + 基线 `docs/test/evidence/engine-slice/e1/engine_bench_baseline_20261225.md`；门禁 `tools/engine_gate.py` 通过（errors=0）并写入 `.github/workflows/ci.yml`；Spike `docs/plan/spike-reports/S-1.md`（6/6 通过）、`S-2.md`（维持 D3、默认 4 线程） |
| E1 进入条件 | 2026-12-25 已满足（用户确认启动）；基线快照提交 `2abcc06`（五 crate 172 / 根 310 / 切片 18 / `app.slint=686`，`ui_gate` 通过） |
| E2 完成（2026-12-25） | `xy-reader-model` 拆分 + `xy-reader-rule`（`ir/` + `exec/`，按 `XY-SPEC-005 v0.2（校订 1）`：`@@` 模板标志、`%%` Interleave、连接符/模板上下文/JS 指令校验、URL options 与 unsupported 诊断、Java 正则语义、`<,{{page}}>`）；S-3 diff **81** 全部四分类归因（legacy_bug 28 / unsupported_1_0 53 / implementation_gap 0 / unexplained 0）；S-4 维持 D2 简化子集；基准 7 项 eval 均不劣于旧引擎；根 346 passed、切片 18 passed、`engine_gate`/`ui_gate`/fixture 通过、`apps/reader-slice/ui` 零 diff；证据 `docs/test/evidence/engine-slice/e2/`、报告 `S-3.md`/`S-4.md`、记录 `XY-IMPL-034`；**待用户确认进入 E3** |
| E3 完成（2026-12-25） | 新建 `xy-reader-js`（`rquickjs 0.13`、每线程 Runtime/每 job Context、默认 4 / 1–6 worker、3s/64MB 超时与重建、端口化 `HttpFetcher`/`CookieStore`/`RuleBridge`），宿主 API 按 92 项对照：77 支持、15 登记不支持；Host 过渡适配 `SharedCookieStore`/`LegacyHttpFetcher`/`HostRuleBridge`；`java.ajax` 401 与旧实现一致、Challenge 单次不重试、Cookie 共享、取消/超时映射；新增 14 + Host 7 测试，旧 `xy-js`（升 rquickjs 0.13）6 项全过；压测 1/4/6 worker 与 ajax 本地回环 4/6 worker（1000 次/组）并回填 013 §6；根 367 / 切片 18 / `engine_gate`/`ui_gate`/fixture 通过、`apps/reader-slice/ui` 零 diff；证据 `docs/test/evidence/engine-slice/e3/`、API 表 `E3-JS-API-对照表.md`、记录 `XY-IMPL-035`；E4 已完成（见下行） |
| E4 完成（2026-12-25） | 新建 `xy-reader-net`（共 21 个 `.rs`（13 src + 7 tests/support + 1 example）、2887 行，`src/client.rs` 303 行；`reqwest 0.12` rustls/http2/brotli/gzip + tokio；内存 CookieStore、`enabledCookieJar` 与 JS/Host 共用、限流解析、挑战三分类、重试退避、URL options、`<,{{page}}>` 模板修复）；Host 删除旧 `LegacyHttpFetcher`/`SharedCookieStore` 适配文件并切到 `NetHttpFetcher`/`MemoryCookieStore`；net 29 + Host 装配 2 + 规则 3 + model 1 测试；S-5a 本地回环 `h2c_br` 12117.6 ops/s（p50 0.305 / p95 0.523 / p99 0.825 ms）、`h1_identity` 15172.1 ops/s（p50 0.456 / p95 0.950 / p99 1.516 ms），证据 `docs/test/evidence/engine-slice/e4/`；根 402 passed / 切片 18 passed / `engine_gate`/`ui_gate`/fixture 通过、`apps/reader-slice/ui` 零 diff；记录 `XY-IMPL-036`；**待用户确认进入 E5** |
| E5 完成（2026-12-25） | 新建 `xy-reader-source`（23 src + 3 tests + harness + 2 文件示例，共 29 `.rs`/5246 行，最大 378 行；依赖 `xy-reader-model`+`xy-reader-rule`+tokio/serde/serde_json/regex，端口注入 JS/Net/Cache）；`CompiledSource` 缓存、五段管线（含 explore/正文清洗/替换链）、`priority_order` 调度、三层许可（源/作业/host）、有界 `CpuPool` 与共享阻塞池、`AppScope`/取消、健康度、失败归一化（Challenge/RateLimited）、20 源流式合批（尾批立即刷新）、`SyncSource`；Host 新增 `EngineBackend::{Legacy,Native}`（默认 Native）、`NativeBookDiscovery`/`NativeChapterSource`/`HostSourceCache`，旧入口与 `source_bridge` 保留；R-1 2 项（默认 Native）与 `e5_native_source_host` 3 项（Native 全流程/清缓存重开、Legacy 回退演练、Reader 异步入口回归）通过；S-7 子集 20 源 P50 53/P95 85 ms、含 ajax、CPU 池 1/4 worker、取消 0 ms、RSS +6.04 MB，证据 `docs/test/evidence/engine-slice/e5/`；根 **419** passed / 切片 18 / `engine_gate`/`ui_gate`/fixture 通过、`apps/reader-slice/ui` 零 diff；记录 `XY-IMPL-037`；**待用户确认进入 E6** |
| M5-1 实测完成（2026-12-26，待确认） | 修复提交 `91f7596`（19 文件，+567/−18；5 项回归，根 419→424）后：固定 R-1 验收集（潇湘 `#2` + 墨坛 A）真实外网 Native 10/10 步全链路通过（`attempts=1`、`fixture_fetches=0`、120.1s，含 22 换源候选与换源后正文）；Legacy 同集对照失败已记录（潇湘连续 4 次网络连接失败、墨坛 7 条、未取得全链路）；Native-only S-7 重跑无劣化（20 源 P50 50/P95 82/max 88/wall 93ms，CPU 1w 190/4w 169ms，取消 30ms/响应 0ms，RSS 3840→9856→13964KB）；Host 主线程 Native 23–26/10–13/18–19ms；全量验收 424/18、fmt/build、`engine_gate` 23 members 0/0、`ui_gate` 686 0/0、fixture 200 OK、schema v11、UI 25 哈希全 OK、备份样例哈希不变；G0-A 复核六维全部 Pass、无未关闭 P0/P1（残余 P2 列明），证据 `docs/test/evidence/engine-slice/e6-m5/g0a_readiness_20261226.{md,json}`、`m5_1_gate_results_20261226.md`、R-1/S-7 20261226 文件；**建议 Go，待用户确认及并发 UI WIP 处置确认** |
| M5-2 完成（2026-12-26，待确认） | 提交 `0a812bc`（283 文件，+2521/−1867；代码/门禁/测试迁移，归档 tag `archive-e6-m5-2-core-feature-host`@`89eb312`）：新建 `xy-reader-app`（core 剩余用例 + feature + host 门面/路由器；`test-support` 可选 feature 承载过渡测试装配），默认依赖仅 `xy-reader-model`；`DataError`/`ChapterSourceAdapter`/`SOURCE_PIN_BASE` 上移 model，data/platform 改依赖 model；壳层新增 `src/composition/` 组合根，`ReaderSliceHost::from_parts(ReaderAppParts)` 端口注入；根 members 23→21；`engine_gate` v1.2（G9 app 默认依赖仅 model）、`ui_gate` 允许组合根引用 platform；干净 worktree 实测 424/18、build 0 warning、fmt、`engine_gate` 21/0/0、`ui_gate` 686/0/0、UI 哈希 25/25、fixture 200 OK、schema v11、UI/`layout.rs` 零 diff、`RequestGenerations` 9 槽未改；证据 `docs/test/evidence/engine-slice/e6-m5/m5_2_*`、记录 `XY-IMPL-038`；**待用户确认进入 M5-3** |
| M5-3 完成（2026-12-26，待确认） | 提交 `618605f`（refactor(engine): M5-3 收口 store 存储层并清理平台与迁移词典/订阅执行器）：新建 `xy-reader-store` 承接原 `xy-reader-data` 全部源码与 platform 的 DB/迁移/备份/blob/诊断实现（迁移 `0001`～`0011` 逐文件字节一致，schema v11 无 `0012+`）；`xy-reader-platform` 去 `source_bridge/`、旧 `xy-*` 与 DB/排版/本地实现，仅保留 `clock/local_date/system_theme` + `lifecycle.rs`（2 单测）+ `browser/` 降级占位（2 单测）；`AppScope` 迁 `xy-reader-model`（source 兼容重导出）；`DictionaryRuleExecutor` 上移 model，`RealDictionaryExecutor` 迁 `xy-reader-rule`（2 单测），`RealFeedFetch`/RSS/Atom/OPML 迁 `xy-reader-net::feed`（2 解析单测 + 4 回环抓取测试）；`LegacySourceDiscovery`/`LegacyChapterSource` 仅留 app `test-support/legacy_bridge`，生产壳层 Native-only；`engine_gate` v1.3（store 入白名单与矩阵、可选 compat/legacy 过渡规则、迁移旧文件长度棘轮）；干净 worktree 实测根 436/102 目标、切片 18、build 0 warning、fmt、`engine_gate` 21/0/0、`ui_gate` 686/0/0、UI 哈希 25/25、fixture 200 OK、schema v11、UI/`layout.rs` 零 diff；证据 `docs/test/evidence/engine-slice/e6-m5/m5_3_*`、记录 `XY-IMPL-039`；**待用户确认进入 M5-4** |
| M5-4 完成（2026-12-27） | 提交 `b8b163a`（refactor(engine): M5-4 迁移 text/local/render 到 xy-reader-* 并删除 store compat）：`xy-text`/`xy-local`/`xy-render` git mv 为 `xy-reader-text`/`xy-reader-local`/`xy-reader-render`（归档 tag `archive-e6-m5-4-text-local-render`@`4581b51`）；store `compat` 的 `parley_adapter.rs`/`text_layout.rs`/`text_layout_tests.rs` 迁 `xy-reader-text/src/`、`local_txt.rs` 迁 `xy-reader-local/src/`，删除 `compat-ports`/旧可选依赖/`src/compat/`；`PageFrame`/`ReaderSurface` 与 `LocalBookStore` 上移 `xy-reader-model` 并保留兼容重导出；platform/app/slice/xy-reader/cli/spikes 导入切换新三 crate；`engine_gate` v1.4（9 引擎 crate、矩阵/棘轮/切片 G7）、`ui_gate` 禁止旧三 crate；根 484/106 目标 + `xy-reader-local` 15、`cargo check`（core/workspace/slice tests）、Android 11 核心 crate `aarch64-linux-android` check、fmt、`ui_gate`、UI/`layout.rs` 零 diff、schema v11、依赖边界全部通过；8 GiB 主机基于 `main a1c8a89` 补跑 `apps/reader-slice` 全量测试 `24 passed / 0 failed / 2 ignored` 通过（证据 `docs/test/evidence/collab/20261227/remote-m5-4-slice-test.md`，已将 `7fd2c3c` cherry-pick 合入）；证据 `docs/test/evidence/engine-slice/e6-m5/m5_4_*`、记录 `XY-IMPL-055`；**全部核查项已勾选；用户已确认进入 M5-5（2026-12-27），待实施与验收；`pre-e6-m5` 回退标签已补建指向 `cf63f7e`** |
| M5-5 完成（2026-12-27，已合入 `main abb950b`） | 基于 `origin/main 417d314` 建 `task/m5-5-417d314`，实现提交 `f98d456`（+ 文档/证据提交）：`pre-e6-m5`@`cf63f7e` 回退演练通过（根/slice check 0、Legacy `source_bridge` 19 passed）；词典/订阅差异关闭（0 未解释差异）；删除 `EngineBackend::Legacy`、app `test-support/legacy_bridge`（19 测试）与 11 个旧 `xy-*` crate（根 members 23→14），`tools/engine-bench` 移除旧引擎基准组，两个 Cargo.lock 纯裁剪无升级；`engine_gate` 升 v1.5（旧 `xy-*` 边 0）；根 workspace 84 目标 396 passed / 0 failed（root 权限 1 项由 `nobody` 复验通过）、切片 24 passed / 2 ignored、切片 build Rust 0 告警、`ui_gate` 741 0/0、UI/`layout.rs` 零 diff、schema v11 无 `0012+`、`cargo tree` 旧 `xy-*` 命中 0、`cargo metadata` 无环、`cfg(target_os)` 仅 platform；fixture 私有语料与 Android NDK 环境受限未执行；归档 tag `archive-e6-m5-5-old-engine`→`417d314`（已推送 tag）；证据 `docs/test/evidence/collab/20261227/remote-m5-5.md` + `remote-m5-5-*`、记录 `XY-IMPL-056`；**M5-5 全部代码/门禁/核查项已完成，待主线审查合入并决定是否打归档 tag** |

| M5-6 完成（2026-12-27） | 基于 `origin/main 8fe4252` 建 `task/m5-6-8fe4252`：`apps/reader-slice` 改名 `apps/reader-desktop`（UI 49 文件哈希一致、`diff -r` 为空、`app.slint=741`、`layout.rs` 字节一致）；新增根 workspace 成员 `apps/xy-doctor`（只读 env/schema/migrations/cache/sources/diagnostics，7 项冒烟，不改业务库）；`engine_gate` v1.6（11 目标 crate + 2 壳，members=15，旧 `xy-*` 边 0，0/0）、`ui_gate` 741 0/0；`cfg(target_os)` 字体选择器迁入 `xy-reader-platform::fonts`；CI 清单扩写并本机逐条执行等价命令留证（无托管 CI 实跑）；根 88 目标 403 passed / 0 failed（含 `xy-doctor` 7 项；root 1 项 `nobody` 复验）、桌面壳 24 passed / 2 ignored、schema v11；fixture 私有语料与 Android NDK 环境受限；新增 `XY-IMPL-057` 与 `remote-m5-6.md`/附件；归档 tag 候选 `archive-e6-m5-6-shells`→`8fe4252`（未创建/未推送） |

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
| v1.0（补充 2：M5 前置） | 2026-12-25 | 按 `XY-ADR-0015` 与用户确认，将 `XY-PLAN-013` M5 前置到 1.0 内：1.0 改为完整 M0–M5（11 crate + `apps/reader-desktop`/`apps/xy-doctor`），取消运行时 `Legacy` 回退（M5-5 删除，`pre-e6-m5` tag 回退）；新增 E6-M5（M5-0～M5-7）与 G0-A/G0-B 双门；K1–K7 更新（K2 旧引擎删除提前到 M5-5、K3 schema v11 不变、K4 壳改名 UI 等价、K7 单程收口）；§2 增 G7；§3.1/3.2/3.3 重写；§4.3 最终接线；§5 E6-M5 全步骤 + E6 最终门；§6 新增 6.2 M5 闸门；§7/§8/§9/§10 更新；§11.1 补充 2 核查；§12 状态与下一步改为待进入 E6-M5；同步 013 补充 4、009 增补 2、ADR-0000 v1.5、ARCH-007 v2.0、总索引与 README |
| v1.0（M5-0 完成） | 2026-12-25 | 用户“开始”后完成 M5-0：（1）旧 crate/`source_bridge` 盘点与 `cargo tree` 落盘；（2）M5 基线快照（419/105 目标、切片 18、`engine_gate` 23、`ui_gate` 686、UI 25 文件哈希、schema v11、备份/恢复/诊断样例、fixture 200 OK）；（3）`XY-SPEC-006/007` 写入 `concurrent_rate` 结论（保留 v11/现状、无 `0012+`）；（4）§6.2.1 排出 M5-2～M5-7 文档责任/命令。主工作区并发 UI WIP 已隔离（不在本轮提交），在干净 worktree `fc90a85` 完成实测；下一步 M5-1/G0-A |
| v1.0（M5-1 实测完成，待 G0-A 确认） | 2026-12-26 | 在干净 worktree `91f7596` 完成 M5-1 实测：Native 真实外网 R-1 10/10 步通过（固定验收集，含换源，`attempts=1`、`fixture_fetches=0`）；Legacy 对照失败记录（潇湘 4 次网络连接失败、墨坛 7 条）；Native-only S-7 重跑无劣化；Host 主线程采样；全量 424/18、fmt/build、`engine_gate` 23/0/0、`ui_gate` 686/0/0、fixture 200 OK、schema v11、UI 哈希 25/25、备份样例哈希不变；G0-A 复核 `g0a_readiness_20261226.{md,json}` 六维全部 Pass、无未关闭 P0/P1（残余 P2 列明），**建议 Go，待用户确认及并发 UI WIP 处置**；M5-1 核查项 1–4/6 已勾选，第 5 项待用户确认；未进入 M5-2 |

| v1.0（M5-1 确认 Go） | 2026-12-26 | 用户确认“确认 go”并确认“2，ui WIP 不属于本任务”；`g0a_readiness_20261226.{md,json}` 更新为 G0-A = Go（user_confirmed=true）、计划 M5-1 核查项全部勾选，状态/下一步改为进入 M5-2 |
| v1.0（M5-2 完成，待确认） | 2026-12-26 | 完成 M5-2 应用层合并并提交 `0a812bc`：`xy-reader-core/feature/host` → `xy-reader-app`，默认依赖仅 `xy-reader-model`，组合根迁壳层 `apps/reader-slice/src/composition/`；旧三 crate 归档 tag `archive-e6-m5-2-core-feature-host`@`89eb312`；干净 worktree 验收根 424 / 切片 18 / build 0 warning / fmt / `engine_gate` v1.2 21 members 0/0 / `ui_gate` 686 0/0 / UI 哈希 25/25 / fixture 200 / schema v11 / UI 与 `layout.rs` 零 diff / `RequestGenerations` 9 槽；证据 `m5_2_*`、记录 `XY-IMPL-038`；同步 ARCH-005 §8.1/ARCH-008/SPEC-003 §2.12 应用层载体与 §6.2.1；核查项全部勾选，待用户确认进入 M5-3 |
| v1.0（M5-3 完成，待确认） | 2026-12-26 | 完成 M5-3 存储与平台收口并提交 `618605f`：`xy-reader-store` 合并 data+platform DB/备份/诊断/blob，迁移与 schema v11 不变；platform 去 `source_bridge` 仅系统能力+`lifecycle.rs`+`browser/` 占位；词典/订阅迁入新 `xy-reader-rule`/`xy-reader-net::feed`；生产壳层 Native-only；旧 `xy-reader-data` 归档 tag `archive-e6-m5-3-reader-data-and-platform`@`bab8100`；`engine_gate` v1.3；干净 worktree 验收根 436/切片 18/build 0 warning/fmt/ui_gate 686/UI 哈希 25/25/fixture 200/schema v11；同步 ARCH-009 v1.1、ARCH-005 §4.2/§8.1、ARCH-007 §2.8、SPEC-003/006/007、§6.2.1 与 §12 记录；核查项全部勾选，待用户确认进入 M5-4 |
| v1.0（M5-4 实现完成，切片全量待补跑） | 2026-12-27 | 完成 M5-4 文本/本地/渲染迁移并提交 `b8b163a`：旧 `xy-text/local/render` → `xy-reader-text/local/render`，store `compat-ports` 删除，`PageFrame`/`ReaderSurface`/`LocalBookStore` 上移 model；`engine_gate` v1.4（22 members，9 引擎 crate），根 484 + local 15、`cargo check`（core/workspace/slice tests）、Android 11 核心 crate check、fmt、`ui_gate`、UI/schema 零 diff 通过；证据 `m5_4_*`、记录 `XY-IMPL-055`；同步 ARCH-007 §2.8、ARCH-009 v1.2、ARCH-005 §8.1、PLAN-009/015、README/总索引/OVERVIEW；切片全量测试待 8 GiB 主机基于 `b8b163a` 补跑后再请用户确认进入 M5-5 |
| v1.0（M5-4 切片验证完成） | 2026-12-27 | 8 GiB 主机基于 `main a1c8a89` 建立 `task/m5-4-slice-test` 补跑 `apps/reader-slice` 全量测试通过（`24 passed; 0 failed; 2 ignored`，rc=0），报告 `docs/test/evidence/collab/20261227/remote-m5-4-slice-test.md` 已 cherry-pick 合入 `7fd2c3c`；M5-4 全部核查项勾选，同步事实基线/当前状态/下一步与 `XY-IMPL-055`；等待用户确认进入 M5-5 |
| v1.0（M5-5 完成） | 2026-12-27 | 基于 `417d314` 建 `task/m5-5-417d314` 执行 M5-5：§5 M5-5 核查项全部勾选，§12 追加 M5-5 完成行与状态/下一步更新；新增 `XY-IMPL-056` 与 `remote-m5-5.md`/附件；同步 README、总索引 v4.81、OVERVIEW、PLAN-009/013、ENG-001/002、ARCH-005/007/009/010/011 的当前状态（不改写历史数字与旧哈希）；归档 tag `archive-e6-m5-5-old-engine`→`417d314` 已推送 |
| v1.0（文档一致性复核） | 2026-12-27 | 按当前代码与 M5-3 记录校准 M5-5 范围：词典执行器与订阅抓取已在 M5-3 迁入 `xy-reader-rule`/`xy-reader-net`，`platform::source_bridge` 已删除；M5-5 剩余为过渡差异复核、删除 app `test-support` Legacy 与旧四件/无引用旧 crate、归档与门禁/注释清理；同步头部一句话、状态与 §12 下一步；不改 M5-4 完成结论与历史记录 |
| v1.0（M5-6 完成） | 2026-12-27 | 基于 `8fe4252` 建 `task/m5-6-8fe4252` 执行 M5-6：§5 M5-6 核查项全部勾选、§12/§13 追加 M5-6 完成记录；新增 `XY-IMPL-057`、`remote-m5-6.md` 及附件；同步 README、总索引 v4.82、OVERVIEW、ARCH-005/007/008/009/011、ENG-001/002、RUNBOOK-001、PLAN-009/013；只改当前状态/追加记录，不改写历史数字/旧哈希/旧证据 |
