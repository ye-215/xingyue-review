# XY-ARCH-010：源与规则执行架构 v1.3
> **现行约束说明（2027-01-01）**：本文后续历史补充中的 `≤400` 行、`≤760` 行硬阈值、“不新增 Route/Overlay/global”等表述属于当时阶段记录，不再作为当前约束；现行规则以 `XY-ARCH-007 v2.1`、`XY-ARCH-008 v1.1`、`XY-ENG-002 v2.0` 与 `XY-DOC-000` 为准。


| 项目 | 内容 |
|---|---|
| 编号 | XY-ARCH-010 |
| 版本 | v1.3（文件名沿用 v1.2 以保持既有链接稳定；2027-01-02 按 `XY-ADR-0026` 补充媒体解析归属与平台播放边界；此前补充：搜索/换源/书源校验超时、并发、软截止与即时上前端模型，2026-12-31；Phase 1 引擎现状；2027-01-01 补充 `XY-ADR-0021` WebView 页面执行架构口径） |
| 日期 | 2026-12-25（2026-12-29 补充缓存归属；2026-12-31 补充搜索调度模型与 Phase 1 现状） |
| 状态 | 现行目标架构；新基线按切片接入，未接部分标 🟡/⬜；`XY-ADR-0020` 调度模型 Phase 0/1 已落引擎层、Phase 2 已落 App 会话与桌面搜索投影，Phase 3 已落换源两轮/deferred、候选择优补齐与共用许可池，Phase 4 已落书源批量/单源真实校验、180s 共享预算、Check host gate 2 与桌面校验 lane/只读投影，Phase 5 已落共享引擎 runtime/SQLite 只读池/JS 与词典池/有界日志/下载协调/sidecar 并发基线（未迁同步桥线程与启动维护线程如实留项），Phase 6 已落观测/合成压测/异步 HTTP 端口/JS Check 门/搜索按钮核心版（真实外网与真机未验，受控例外保留） |
| 适用范围 | 新基线 `xy-reader-*` 的源、发现、搜索、换源、书源校验、详情、目录、正文、替换/目录/词典规则、订阅抓取；旧 `xy-source/xy-rule/xy-js/xy-net` 作为迁移来源 |
| 上位依据 | `XY-ARCH-003 v1.1`、`XY-ARCH-007 v2.0`、`XY-ARCH-009 v1.0`、`XY-ARCH-011 v1.2`、`XY-ADR-0012`、`XY-ADR-0013`、`XY-ADR-0015`、`XY-ADR-0020`、`XY-ADR-0021`、`XY-ARCH-005 v1.2`、`XY-ARCH-004 v1.0` |
| 同步依据 | `XY-COMPAT-001 v0.5（补充 1）`、`XY-SPEC-003 v2.3`、`XY-SPEC-005 v0.2（校订 1）`、`XY-SPEC-007 v2.2`、`XY-ADR-0008`（加注）、`XY-PLAN-006 v1.1`、`XY-PLAN-008 v1.0`、`XY-PLAN-013 v1.0（补充 4）`、`XY-PLAN-014 v1.0（补充 2）`、`XY-ADR-0020`、`XY-ADR-0026`、`XY-PLAN-030`、`XY-PLAN-040` |
| 最近同步 | 2026-12-31 Phase 5 落线程池/DB/日志/下载/sidecar 基线（`XY-IMPL-094`，`XY-SPEC-003 v2.1`）：§10 同步共享 runtime/只读连接池/JS 池/日志/下载协调/sidecar 门禁已实现与未迁项说明；此前 Phase 4 落书源批量校验（`XY-IMPL-093`，`XY-SPEC-003 v2.0`）：§10 现状同步校验阶段/调度/预算/并发/门禁/lane 已实现，共享 runtime 与 JS 门隔离等仍待 Phase 5；此前 Phase 1 落引擎会话（`XY-IMPL-090`）：§10 更新现状差距（引擎会话/软截止/有界队列/超时诊断/host gate 已实现；App/传输 UI/换源两轮/补齐/校验并发与共享 runtime 待后续 Phase）；目标参数与待压测项不得写成达标 |

---

## 0. 摘要与现状

**结论：源体系是严格档共享区域，必须把“规则语义/编排”“网络与 JS 执行”“数据与缓存”“平台能力”拆开。Core 定义端口与不变量，Data 负责源/规则/缓存，Platform 提供 HTTP、编码、JS 运行时与解析适配，Feature 只消费用例结果。**

现状（2026-12-25 快照；M5 阶段更新见下方）：

- 旧基线已有 `xy-net`、`xy-rule`、`xy-js`、`xy-source` 等实现与兼容语料；
- 新基线已完成 `XY-PLAN-008` **P1/P2/P2b/P3/P4**：`BookDiscoveryPort` 四方法统一携带 `SourceRequestContext`（取消/超时）并返回 `SearchBooksResult { items, failures }`，结构化 `SourceFailure`/`SourceErrorKind` 与 `ReadingError::SourceFailed`/`DataError::SourceFailure` 落地；Platform `source_bridge/` 以 `LegacySourceDiscovery`/`LegacyChapterSource` 适配旧 `xy-source` 引擎，支持 HTML/JSON 规则、章节 `url,{json}` options、`fixture://`/非文本源不接管、超时/取消/错误映射；P2b 起生产路径注入 `QuickJsEvaluator`（3s/64MB、每任务隔离 Runtime），`Env` 取消令牌可中断规则钩子内 JS，字段级 `@js:` 异常转 `Script`，通过零外网 MockFetcher 测试；P3 起 Host `CompositeBookDiscovery`（启用真实文本源只走真实、否则夹具、不回落）与 `HostChapterSourceRouter`（本地/夹具/在线）已接入切片，搜索部分/全部失败与重试已上 UI，本地回环集成测试 + 桌面实测通过（`XY-IMPL-029`）；P4 起 Platform `source_bridge/dict.rs` 以 `RealDictionaryExecutor`（`http(s)` GET URL 模板 + `xy_source::java_url_encode` + 旧 `xy-rule::eval_string` 显示规则 + QuickJS，15s/2 次/4MB）实现 Data 内部 `DictionaryRuleExecutor`，`source_bridge/feed.rs` 以 `RealFeedFetch`（旧 `xy-net` HTTP + `xy_net::parse_feed` 解析 RSS 2.0/Atom 1.0/RDF，20s/2 次/8MB）实现 `FeedFetchPort`；Host `CompositeDictionaryExecutor`（`fixture://dict` 走夹具、其余真实）与 `CompositeFeedFetch`（`fixture://` 走夹具、其余真实、失败不回落）已接线，`RefreshSubscription` 失败记录 `user_message()` 友好状态并保留旧条目/已读/进度；Platform 为词典显示规则直接新增 `xy-rule` 依赖；Host 本地回环集成测试 2 项、Go 工具链与 `compat-scan` 复跑与归档一致（`XY-IMPL-030`）；
- **2026-12-25 当时边界（已由下方现状更新覆盖）**：Host/切片已接双轨与生产 JS 规则，但当时仅通过 `127.0.0.1` 本地回环与 Xvfb 桌面实测，真实外网站点/HTTPS/自签证书与 Windows/Android 尚未实机验证；当时 UI 主线程仍同步调用在线 Host 接口（搜索/详情/正文/词典/订阅刷新），异步化尚未完成（现已完成，见下）；订阅 `enclosure`/`media:*` 尚未映射（`cover_url`/`media_url=None`）；
- 替换净化（VS-10）已接入阅读链路，**不得改写原始缓存**；规则管理（VS-09）只做 CRUD，不执行规则。

**现状更新（2026-12-27，M5-4 后）**：

- M5-1 真实外网 R-1 已通过并支撑 G0-A Go；M5-3 已将 `RealDictionaryExecutor` 迁至 `xy-reader-rule`、`RealFeedFetch` 迁至 `xy-reader-net::feed`，并删除 `xy-reader-platform::source_bridge`；生产壳层为 Native-only，`Legacy` 仅在 `xy-reader-app/test-support` 保留作回退对照，待 M5-5 删除；旧四件 `xy-rule/js/net/source` 仍待 M5-5 退场。
- UI 在线路径已异步化（`XY-IMPL-031/032`）；仍需完成 M5-5 过渡差异收口、M5-7 全量 R-1～R-7 复跑，以及自签证书、完整站点脚本覆盖与 Windows/Android 实机验证；订阅 `enclosure`/`media:*` 仍未映射。

本文定义目标架构与迁移路径，不要求一次性重写旧引擎。

---

## 1. 目标与非目标

### 1.1 目标

1. 同一书源、同一规则在不同平台得到**一致的可解释结果**；
2. 源失败、规则错误、JS 超时、站点改版不拖垮整个应用，能定位到 `stage/field/rule/source/request`；
3. 网络、JS、解析、缓存、存储各自可替换、可测试、可取消；
4. 用户源/规则/缓存边界清晰：清缓存不删书源/规则/书架，替换净化不改写原始正文缓存；
5. 未接入或平台不支持时显式失败或降级，不静默返回空结果。

### 1.2 非目标

- 不在本文重写 Legado JS API 菱形兼容矩阵（以 `XY-COMPAT-001` 为准）；
- 不规定具体 HTML/CSS/XPath 解析库选型；
- 不承诺 WebView 登录态、验证码绕过、RAR、非对称签名（沿用 C3）；WebView 页面执行按 `XY-ADR-0021` 在 1.0 内仅 Windows 提供受控最小集（`webView:true`/`webJs`/`java.webView*`/`startBrowser*`），不含 `getVerificationCode`/登录态；
- 不在当前阶段实现源登录、规则调试器、WebDAV、插件市场（属 P2，除非切片明确纳入）。

---

## 2. 分层与依赖方向

```text
┌─────────────────────────────────────────────────────────────┐
│ Feature / App Shell                                          │
│  搜索页、发现页、详情页、阅读页、书源管理、规则管理           │
│  只调用 Host/Feature 用例，展示快照/结构化错误               │
└──────────────────────┬──────────────────────────────────────┘
                       │ UseCase / State
┌──────────────────────▼──────────────────────────────────────┐
│ Core（严格档）                                               │
│  源/规则语义、Search/Explore/Detail/Toc/Content 结果模型      │
│  BookDiscoveryPort、ChapterContentPort、RuleEngine 端口语义  │
│  导入校验、查询组合与错误上下文                               │
└───────────────┬──────────────────────────────┬──────────────┘
                │ 端口调用                      │ 端口实现
┌───────────────▼──────────────┐   ┌───────────▼──────────────┐
│ Data（严格偏标准）            │   │ Platform（标准，边界严格）│
│ Source/Rule Repository       │◀──│ 实现 Data 的 Store 端口   │
│ Source import adapter        │   │ HTTP / 编码 / 重定向      │
│ Search cache / Content cache │   │ JS 引擎 / HTML/CSS/JSON   │
│ 缓存命中与失败回退编排        │   │ 文件/安全存储/平台能力    │
└───────────────┬──────────────┘   └──────────────────────────┘
                │
┌───────────────▼──────────────────────────────────────────────┐
│ Host：组装端口实现、时钟、配置、能力查询；不写业务规则        │
└──────────────────────────────────────────────────────────────┘
```

依赖规则：

- Core 不允许出现 HTTP 客户端、SQLite、JS 引擎、HTML DOM、平台类型；
- Data 可以依赖 Core，不依赖 Platform 具体实现；
- Platform 实现 Data 的数据源/Store 端口及 Core 语义端口；`platform → data` 仅限端口实现，禁止依赖 Repository 实现或业务编排（见 `XY-ARCH-009 §2.2`）；
- Feature 不直接依赖 `xy-net/xy-rule/xy-js/xy-source` 或平台实现；
- 旧 `xy-*` 在迁移期可作为 Platform/Data 内部实现被适配，不得反向成为 Core/Feature 依赖。

---

## 3. 源生命周期与主流程

### 3.1 书源生命周期

```text
导入（JSON/文本/URL）
  → 兼容解析（Legado DTO → 内部规则模型）
  → 静态校验（必填字段/正则语法/规则类型/URL 形状）
  → 幂等 upsert（按 source key；导入结果 added/updated/failed）
  → 保存（书源 + 分组 + 规则集，本地事务）
  → 启用/停用/编辑/导出
  → 运行期匹配（搜索/发现/详情/目录/正文/订阅）
```

约束：

- 导入失败不破坏已存在源；同一批导入幂等；
- 外部 Legado JSON 字段不进入 Core 模型；`BookSourceImportPort` 负责映射；
- 运行期坏正则/坏脚本不得使应用崩溃：记录上下文并跳过该规则/源，返回可解释错误；
- 源删除时明确是否影响书架书/进度：既有书可保留来源引用或标记不可用，不得静默删用户数据。

### 3.2 搜索流程（目标；调度细目见 `XY-ADR-0020`）

```text
查询 → 选择启用源（按分组/范围；N=可搜索源数）
  → 按 N 计算并发许可 C_eff（分档、受全局/每 host gate 约束）
  → 固定许可从队列取源，每源独立任务/取消令牌/单源 60s 预算
  → 规则引擎：请求构造 → HTTP → 解析 → 结果归一化
  → 任一源成功立即发事件（结果队列有界，按 source_key 合并）；失败/超时/取消同样更新原子计数
  → UI 每 16ms drain 并按帧合并，首成功即进入 Streaming 展示
  → 到 120s 软截止：停止派发新源 → 在途收尾 → 暂停（保留剩余队列，可继续或停止）
  → 完成/停止后按需写搜索历史/可选缓存
```

- **并发分档**：桌面 N=1～4→N、5～16→8、17～64→12、65～200→16、201+→24；低配 1～4→N、5～16→6、17～64→8、65+→12；`C_eff = min(档位, N, 可用搜索网络配额, 设备上限)`；搜索/换源共用每 host 5，每 host 8 仅上限；全局网络在途 64、交互保底 16。并发许可不是线程数（搜索 lane 1 线程 + 共享 engine runtime）。
- **超时**：单源 60s，不重试；15s 仅 UI 进度提示，不取消任务；`实际截止 = min(源剩余预算, HTTP 15/15/60/60s, WebView 10s, JS 3s)`。取消 15s 整体硬超时。WebView 页面任务单页超时 `min(源剩余预算, 10s)`，不占 HTTP host gate，复用 sidecar 并发门禁（桌面 2/低配 1），父取消/停止/软截止立即 kill 回收。
- **软截止**：120s 到点进入 Draining；停派新源、在途继续、不补位、结果继续回传；在途归零后进入 Paused 并释放搜索 lane；继续只对 Paused 有效并重置窗口；Stopped 为终态不可继续，只能新发起。UI 显示已扫描/在途/待搜索；暂停期间新搜索丢弃旧暂停会话。
- **部分成功**：一个源失败不影响其他源返回；全部失败才返回整体失败，并携带每个源的错误摘要；
- **失败与诊断**：源失败进入进度与失败明细环形缓冲；`timeout_stage/phase/source_key/elapsed_ms/rule_fragment` 随失败记录；用户取消 `cancelled_by_user` 不计源健康；软截止暂停不算失败；
- 取消/离开页面后，所有在途源任务停止发起新请求；用户停止 1s 内 UI 进入停止中/已停止，不等后台 join；
- 搜索结果必须归一化为 Core 的 `BookSearchResult`，不得把 HTML/JSON 原始结构带入 Feature；源数 >1000 时 UI 提示建议按分组，不静默截断。

### 3.2.1 换源候选搜索与补齐（目标）

```text
首轮：并发 ≤24、每 host 5，单源 15s；成功候选立即显示；超时源标 UNKNOWN 进 deferred
  → 首轮队列清空后自动进入第二轮：仅重排 deferred，单源 25s，最多一次
  → 首轮软截止 60s；第二轮软截止 30s（从真正开始派发时计时）
  → 候选成功即先展示；详情/目录/字数后台补齐（共享 runtime，并发 8，单源 30s，不重试）
  → 补齐结果按 source_key 合并更新对应行，不整表重绘；随会话取消
```

- 软截止交互遵循 `XY-ARCH-011 §2.4`；继续顺序固定“首轮剩余 → 第二轮 deferred”；UI 分轮显示，deferred 不混入首轮已扫描计数。
- 首轮失败/超时不得因候选已展示而丢弃诊断；第二轮仍失败的候选保留 `UNKNOWN` 并允许用户手动重试/确认。
- 补齐不占搜索 lane、不另开 host gate（复用搜索/换源每 host 5），避免同站实际并发叠加为 7；补齐失败在行内标“详情待补齐”，不阻塞换源确认。

### 3.2.2 书源校验（目标）

- 单源总预算 180s，覆盖搜索/发现/详情/目录/正文各阶段；内层超时取 3.2 口径；并发桌面 8 / 低配 4 / 最大 16，使用共享 engine runtime 许可而非每批新建线程池；独立每 host 2 gate（不与搜索/换源共用）。
- 软截止 600s，遵循 `XY-ARCH-011 §2.4`；每完成一源立即更新对应行与进度；失败不自动重试，用户可手动重试失败项；校验失败不写回成功状态或清空既有可用书源。

### 3.3 详情与目录

- `BookDiscoveryPort` 负责 `search_books`、`load_book_detail`、`fetch_chapters`、`resolve_book_url`；
- 详情包含封面、作者、简介、来源、目录入口等 Core 字段；封面下载属于缓存/平台能力；
- 目录归一化为有序章节列表；空目录、站点改版、解析异常均返回明确错误，不以空列表冒充成功；
- 换源（VS-11）必须走整书原子替换与进度/书签重定位，不在此处绕过 Data 事务。

### 3.4 正文加载

```text
LoadChapter(book_id, chapter_ref)
  → 命中缓存？(raw cache)
      → 是：读取原文
      → 否：ChapterSourceAdapter 取文 → 写 raw cache
  → 替换净化（标题/正文范围、顺序、启停）
  → 返回净化后的正文；原始缓存不变
  → 排版（Platform/Reader）
```

- 正文缓存按 `(source_id, book_url, chapter_url/index)` 等稳定 key 管理；
- 网络抓取与缓存写入不包在同一个数据库事务里：网络成功后再写缓存；写缓存失败不否定已取得的正文（按策略降级）；
- 替换净化只影响展示/排版输入，不回写 raw cache；
- 目录规则、词典规则各自有独立执行入口，不混入正文替换链。

### 3.5 订阅抓取

- `FeedFetchPort` 负责真实抓取与解析（RSS/Atom/媒体 feed）；文章/音频/视频/漫画统一归一化为 `FeedArticle`（含内容类型）；
- 抓取失败保留旧条目与上次成功时间/失败状态；不因刷新失败清空订阅源；
- 媒体播放/下载/转码属平台岛；无能力时保留内容模型并降级为占位/外部打开；
- **P4 落地（`XY-IMPL-030`）**：Platform `RealFeedFetch` 只接受 `http(s)://`，以旧 `xy-net` HTTP（20s、2 次重试、8MB、Accept 声明 RSS/Atom/XML）取回后走 `xy_net::parse_feed`（RSS 2.0 / Atom 1.0 / RDF）；映射 `article_key=guid`、`link`（空则最终 URL、相对链接按最终 URL 解析）、`title`、`summary`、`content=content_text`（缺失回退摘要）、`sort_key`、`published_at`/`pub_date`、`content_type`（`Image→Article`，其余沿用源类型）；失败映射 `ReadingError::SourceFailed`（`Network`/`Timeout`/`Parse`/`Unsupported`）且不回落夹具；Host `CompositeFeedFetch` 按 `source.source_url` 前缀 `fixture://` 走 `FixtureFeedFetch`，其余走真实；`RefreshSubscription` 失败时写 `last_update_status=error` 与 `error.user_message()`（不含内部结构/snippet），旧条目/已读/进度保留；`enclosure`/`media:*` 尚未映射。

---

## 4. 规则与执行引擎

### 4.1 规则域

| 规则域 | 作用 | 归属与说明 |
|---|---|---|
| 发现/搜索规则 | 构造请求、解析结果列表 | Core 语义；Platform 执行 HTTP/解析 |
| 详情规则 | 解析书籍元数据 | 同上 |
| 目录规则 | 解析章节列表 / 本地 TXT 分章 | 本地 TXT 已由 `LocalTxtParserPort` 落地；在线目录后续接入 |
| 正文规则 | 提取正文、下一页、标题 | 输出归一化为章节正文 |
| 替换净化规则 | 标题/正文净化（字面量、正则、删除） | 已由 `ChapterTextFilterPort` 落地；不改 raw cache |
| 词典规则 | 选词匹配与释义展示 | 规则 CRUD 已落地；查词应用 VS-21；P4 起 `RealDictionaryExecutor` 执行 `http(s)` GET URL 模板（`{q}`/`{{q}}`/`{{key}}`，UTF-8 `java_url_encode`）+ 旧 `xy-rule` 显示规则子集（空规则取正文纯文本，`@js:` 走 QuickJS），失败压成单句可读原因且不泄露 snippet/规则/请求；`fixture://dict` 仍走 `FixtureDictionaryExecutor` |
| 订阅规则 | RSS/Atom/OPML 解析与更新 | 平台/数据边界，不与书源 JS 规则混用 |

### 4.2 Legado 兼容层与 XY-IR

- 外部保留 Legado 书源 JSON/JS 方言兼容（`XY-COMPAT-001 v0.5（补充 1）`）；
- 内部规则规范化以 `XY-ADR-0008`（实施时点经 `XY-ADR-0012` 修订）/ `XY-SPEC-005 v0.2（校订 1）` / `XY-PLAN-013 §5.1` 为准：**1.0 内在 `XY-PLAN-014` E2 新写 `xy-reader-rule`（IR + 执行器），E3–E5 接入 Host 并经 `EngineBackend { Legacy, Native }` 灰度切换；E6-M5 收口（G0-A Go 后，M5-5 删除旧 `xy-rule`/`source_bridge`，`XY-ADR-0015`）**；旧 `xy-rule` 在 G0-A 前保留为回退与词典现状实现，不得把未实施项写成已落地；
- **MD3 开发文档对照**：`Legado-with-MD3` 开发文档仅作为规则语义与差异发现参考，不自动扩大 1.0 范围；1.0 边界以 `XY-COMPAT-001 v0.5（补充 3）§12.6/§12.8` 与 `XY-SPEC-005 §4.1` 为准（`@@` 为模板标志、`%%` 为交替取值、XPath/正则按声明范围、URL options `retry/proxy/type` 显式映射或 `Unsupported`；WebView 页面执行按 `XY-ADR-0021` 仅 Windows 纳入受控 MVP，登录态/`getVerificationCode`/Rhino 全量互操作/扩展字段不做）；差异按四分类归因，未说明差异不得进入 S-3 通过结论；
- 兼容层职责：Legado 字段/DTO 映射、模板/函数语义、JS 宿主桥接、编码与解析差异；Core 只看到归一化规则与结果；
- 同一规则在跨平台引擎实现上跑同一套契约测试/语料；能力缺失在 `XY-ARCH-009` 显式标记，不静默降级。

### 4.3 JS 执行边界

JS 规则/脚本是不可信输入，必须按沙箱边界执行：

- JS 运行时按 `XY-ADR-0013`（D3）：4–6 个专用 OS 线程（默认 4），每线程独占 1 个 `Runtime` 跨 job 复用，每 job 新建 `Context`，`jsLib` 只在 job 内执行一次，`put/get` 变量存 host 侧 job 作用域；不复用可变全局状态；超时/超内存/崩溃式错误丢弃该线程 Runtime 并重建；
- 显式白名单桥接（网络、编码、缓存、时间等），不暴露文件系统、进程、宿主内部对象；
- 超时、内存、递归/栈深度有限制；基线值：单任务超时 3s、每 Runtime 内存 64MB（来自 `XY-SPEC-003 §5` 与 `XY-ADR-0013`，可按平台调整但不得取消上限）；
- 触发取消后停止后续阶段；超时/异常映射为结构化 `Rule/Script` 错误，附 `stage/field/rule/response_snippet(≤2048)` 诊断信息；
- 不允许把脚本字符串/响应全文无上限写日志；诊断只保留截断片段与脱敏信息。

### 4.4 解析与归一化

- HTML/CSS/XPath/JSON/JSONPath/正则/模板的解析均在 Port 之后或 Core 纯规则模块中完成，返回领域模型；
- 编码探测、重定向、压缩、Cookie/Headers 由 Platform/HTTP 适配处理；Core 不感知传输细节；
- 归一化包括 trim、空白折叠、相对 URL 解析、章节序号、去重键、空值处理；保持确定性，便于语料回放。

---

## 5. 失败、超时、重试与源健康

### 5.1 错误分类

至少区分：

| 类别 | 例子 | 处理 |
|---|---|---|
| `Network` | DNS/连接/HTTP 状态 | 可重试；保留旧缓存/旧结果 |
| `Timeout` | 单源搜索或详情/目录/正文超时（`timed_out=true`） | 可重试；不写错误缓存；多源搜索保留其他源成功项 |
| `Unsupported` | 非文本书源/未安装 JS 导致 `@js:` 不可执行/未知能力 | 显式失败并带 `stage`/`field`，不静默返回空结果 |
| `Parse` | 选择器无结果、HTML 结构变化 | 标记源降级；给字段上下文 |
| `Rule` | 坏正则、模板错误 | 运行期跳过该规则并记录；保存时静态校验 |
| `Script` | JS 异常/超时/超内存 | 该源失败；不崩溃；可诊断 |
| `Cancelled` | 用户取消/离开页面 | 静默结束；不写错误缓存 |
| `Challenge` | 反爬挑战：HTTP 403/429/503、HTML 挑战标记、TLS 握手重置（`ChallengeKind = HttpStatus(403/429/503) \| HtmlMarker \| TlsHandshakeReset`） | **不自动重试**；返回可读文案（不泄露响应片段/规则/请求）；不计源健康失败（口径见 `XY-PLAN-013 §5.5`） |
| `RateLimited` | 限流（429/503 且可退避，或响应限流标记） | 按退避上限做有限重试；仍失败按 `RateLimited` 归类并计源健康；`Challenge` 与 `RateLimited` 的变体与 `user_message()` 按 `XY-SPEC-003 v1.5` |
| `Platform` | 引擎未接入/权限/SDK 失败 | 显式 `Unsupported`/`Platform`/`PermissionDenied` |

> `SourceFailure.stage` 使用稳定小写标记：`search`/`explore`/`detail`/`toc`/`content`/`dictionary`/`resolve`（`resolve_book_url` 的 `bookUrlPattern` 非法正则失败）；`field` 记录规则字段（如 `bookList`/`chapterList`/`bookUrlPattern`/`sourceType`），`response_snippet` 按字符截断 ≤2048，只供诊断、不得直接展示正文或敏感信息。

### 5.2 重试策略

- 仅对幂等、瞬时错误做有限重试（次数/退避有上限）：超时、5xx、**传输层连接重置 → `Network`（可重试）**；
- **场景级重试（`XY-ADR-0020`）**：普通搜索不重试；换源首轮 15s 超时进入 deferred、不立即重排，首轮队列清空后第二轮 25s 重试一次；候选补齐 30s 失败不重试；书源校验 180s 失败不自动重试、可手动重试失败项；
- **TLS 握手重置 → `Challenge(TlsHandshakeReset)` 不重试**；`Challenge`（403/429/503/HTML 标记/TLS 握手重置）一律不自动重试，`RateLimited` 可退避重试；
- 解析错误、规则错误、4xx 不盲目重试；用户取消 `cancelled_by_user` 与软截止暂停不算失败，不触发重试；
- 同一源短时间内连续失败可进入“降级/冷却”状态，降低并发或暂时跳过；冷却后在用户手动刷新或下一次会话恢复；
- 源健康状态是派生读模型，不是用户权威数据；清理缓存/重装不得丢失书源本身。

### 5.3 部分成功与用户可见性

- 多源搜索返回 `items` + `per_source_errors`（或等价结构）；UI 展示“部分源失败”与可定位诊断；
- 搜索/换源/校验以增量事件和原子计数投影到 UI：已扫描/成功/失败/超时/取消/在途/待搜索/deferred/第二轮计数；结果队列满按 `source_key` 合并时计数不丢（`XY-ARCH-011 §2.3`）；
- 普通搜索 15s 仅显示进度提示，不取消任务；到 120s 软截止显示“正在收尾/已暂停（可继续或停止）”，暂停态显示已扫描、在途 0、待搜索；停止后 UI 1s 内进入已停止且不可继续；
- 换源候选每个成功即显示；UI 分轮展示“首轮已扫描 X/N、在途 Z、待搜索 Y、deferred D”“第二轮已重试 W/D”；占位/未完成候选标“详情待补齐”而非伪装完整；
- 详情/目录/正文失败时优先回退到已有缓存并标明“来自缓存”；无缓存则明确错误；
- 不把“源返回空页面”与“源请求失败”都展示为“没有内容”。

---

## 6. 并发、取消与背压

> 以下为 `XY-ADR-0020` / `XY-ARCH-011 v1.2` 目标态口径；当前实现差距见 §10。

| 工作 | 执行位置 | 规则 |
|---|---|---|
| UI 更新 | UI 主线程 | 禁止网络/JS/大文件/长事务阻塞；每 16ms drain 搜索/换源结果并按帧合并 |
| 搜索/换源调度 | 搜索 lane 1 专用线程 + 共享 engine runtime | lane 只归属当前搜索/换源会话，Paused 释放 `block_on` 回待命；并发用许可按 N 分档（桌面 24/低配 12 为上限），不是线程数；共用每 host 5，全局在途 64（交互保底 16） |
| 书源网络抓取/补齐 | 共享 engine runtime | 搜索/换源/校验/补齐共享，不为每次操作建池；单源独立取消与超时；请求失败不阻塞其他源 |
| 换源候选补齐 | 共享 engine runtime | 不占搜索 lane；并发 8、单源 30s、失败不重试；复用搜索 host gate 5；按 `source_key` 合并更新行，随会话取消 |
| 书源校验 | 共享 engine runtime 许可 | 桌面 8/低配 4/最大 16；单源 180s；独立每 host 2；不建每批固定线程池 |
| JS 评估 | JS 专用 OS 线程池 | 桌面 4/低配 2（默认 4 沿用 `XY-ADR-0013`）；每线程独占 1 Runtime、每 job 新建 Context；默认超时 3s（可配 3～8s）/内存 64MB，超限重建；词典 JS 另池桌面 2/低配 1，等 200～300ms 回退缓存 |
| SQLite | 单写连接 + 只读连接（桌面 2/低配 1） | 写串行；读并发；读写分离后统一走 DB 通道或 `spawn_blocking`；busy timeout；网络不包在事务中 |
| 缓存/文件 | 后台任务 | 大文件流式；写失败可降级；章节缓存维护 1 线程 |
| 排版/渲染 | 平台排版/渲染任务 | 仅保留最新 generation，旧结果丢弃 |

- 取消令牌支持父子继承：页面退出/切书/新搜索/停止取消旧任务；停止时注销子令牌；搜索会话对象持有剩余队列、deferred、令牌，AppScope/门面只保留当前会话句柄；
- 软截止状态机（Run→Draining→Paused/Stopped，仅 Paused 可继续，Stopped 终态）与超时/背压细则见 `XY-ARCH-011 §2.2～2.5`；UI 只做只读快照投影，不复制状态机；
- 结果队列有界（默认参考 256/512，待压测）；满时按 `source_key`/`detail_key` 合并；进度计数用独立原子变量，队列满可丢结果事件但不丢计数；失败明细有界环形缓冲；
- 取消/离开页面后不再派发/发起新请求；取消是正常结果，不写失败缓存、不扣源健康；
- 不建立全局可变单例；并发池由 Host/Platform 注入，Feature 不直接创建线程池；线程数不随源数增长。

---

## 7. 数据与缓存归属

| 数据 | 归属 | 性质 | 清理/回退 |
|---|---|---|---|
| 书源、源分组、规则集 | Source/Data | 用户权威 | 清缓存不删；备份包含 |
| 搜索历史 | Search/Data | 用户数据/可配置 | 按设置清理；不等于缓存 |
| 搜索/发现临时结果 | Search/Data | 派生缓存 | 可清；失败可回退旧缓存 |
| 章节原始正文 | Reader/Data + Blob | 派生缓存 | 可清；书/进度保留 |
| 净化后正文 | 不落库/或派生缓存 | 派生 | 由 raw cache + 规则重算 |
| 订阅源/已读/收藏 | Subscription/Data | 用户权威 | 清缓存不删 |
| 订阅条目/正文缓存 | Subscription/Data | 派生缓存 | 刷新失败保留旧条目 |
| 源健康/最近错误 | Source/Search 读模型 | 派生状态 | 可重建；不替代用户数据 |
| 登录态/Token/Cookie | Platform 安全存储（P2）；1.0 新引擎只有内存 `CookieStore`（`enabledCookieJar` 按源会话 CookieJar，不落盘） | 敏感 | 不入普通表/日志/诊断；登录态凭证 1.0 不开放（P-01 安全存储后） |

- 章节正文唯一持久化落点归阅读层 `ChapterContentService`（`xy-reader-store`）；源引擎仅保留进程内 `MemorySourceCache`，不再写 `source_raw/` 或 `source_content:*`；
- 缓存 key 必须包含源/书/章节或文章标识，避免跨源串内容；**受控例外（2026-12-29 补充，部分修订本条）**：`XY-PLAN-025 v1.1` / `XY-ADR-0019` 允许同一 `book_id` 在换源后按**逻辑章节序号**只读回退旧 `source_key` 的已缓存正文，读取结果必须标明来源为旧源；不得跨 `book_id`、错章或不同书复用；手动刷新/重新下载必须绕过缓存写入当前源并覆盖显示；该例外只适用于章节正文缓存，不适用于规则、搜索、订阅等其它内容；
- 版本/结构变更时缓存可失效重建，但用户数据迁移必须走版本化迁移，不可直接删库；
- 诊断导出只含计数/版本/错误摘要，不含正文、规则内容、Cookie/Token。

---

## 8. 测试与兼容性

- **规则单元测试**：模板、正则、选择器、编码、URL 解析、空结果；使用固定 HTML/JSON 夹具；
- **引擎契约测试**：同一组输入/规则/期望结果在不同 Platform 实现上跑同一套断言；
- **兼容语料回放**：沿用 `XY-COMPAT-001` / `tools/compat-scan` / corpus 工具链；区分“引擎确定性失败”和“站点观察失败”；
- **失败注入**：超时、5xx、重定向循环、坏编码、坏正则、JS 死循环/超内存、取消；
- **跨平台能力矩阵测试**：未实现能力必须返回 `Unsupported`，不能返回空成功；
- **性能/资源**：单源超时、队列上限、JS 内存限制、搜索部分成功延迟；补充 `XY-ADR-0020` 验收：软截止状态机（Draining 不补位、Paused 释放 lane、Stopped 不可继续、连续继续防重入）、结果队列满时原子计数不丢、首个成功即时上前端与 16ms 合批、换源首轮/第二轮分轮计数与 deferred 顺序、校验并发/每 host 2 与 180s 单源预算、超时 `timeout_stage/phase` 可定位；
- **数据边界测试**：清缓存保留源/书架/进度；替换净化不改 raw cache；备份恢复后规则/源可用。

---

## 9. 迁移路线

**阶段 1：过渡适配（已完成，`XY-PLAN-008` P1～P4，`XY-IMPL-027`～`030`）**：把旧 `xy-source/xy-rule/xy-js/xy-net` 包在实现 `BookDiscoveryPort` / `ChapterSourceAdapter` 的 `source_bridge` 适配器后，由 Host 注入（双轨发现/三路正文/词典与订阅双轨）；新基线业务层只认端口；核心错误与取消契约、友好文案、UI 异步化（`XY-IMPL-031/032`）随之落地。

**阶段 2：目标引擎（`XY-PLAN-013` 目标架构，1.0 前按 `XY-PLAN-014` 执行 E1–E5）**：

1. **文档/夹具/门禁（E1）**：关闭 `XY-PLAN-013 §12.2` 冲突，固化 200 源夹具、criterion 基准与 `tools/engine_gate.py`；
2. **新内核五 crate**：`xy-reader-model`（E2 前拆出）+ `xy-reader-rule`（E2）+ `xy-reader-js`（E3，`XY-ADR-0013`）+ `xy-reader-net`（E4）+ `xy-reader-source`（E5）；
3. **Host 切换（E5，已完成）**：`EngineBackend { Legacy, Native }` 灰度切到 `Native`，旧四件与 `source_bridge` 在 G0-A 前保留作回退与词典/订阅；G0-A No-Go 时停止 M5、以 `Legacy` 发布 1.0；
4. **1.0 内结构收口（E6-M5，G0-A Go 后；`XY-ADR-0015`、`XY-PLAN-014（补充 2）`）**：M5-0 文档/基线冻结 → M5-1 真实外网 R-1 + Native-only 基线 + G0-A → M5-2 `xy-reader-app` 合并 → M5-3 `xy-reader-store` → M5-4 `text/local/render` 合并 → M5-5 词典/订阅迁移并删除旧四件/`source_bridge`/运行时 `Legacy` → M5-6 `apps/reader-desktop` 改名/`apps/xy-doctor`/门禁扩写 → M5-7 R-1～R-7 全量复跑 + G0-B；随后 E6 最终发布门；
5. **持续回归**：每次引擎/规则修改跑兼容扫描、200 源差分与失败注入；按 `XY-ARCH-009` 逐项更新平台能力状态（Android/Windows 未实测保持 🟡/⬜）。

---

## 10. 未决问题

- ~~Android 新基线壳的 JS 引擎选型（rquickjs 复用/其他）需平台 ADR~~ **已由 `XY-ADR-0013` 关闭**：1.0 统一 `rquickjs 0.13`（S-1 验证），Android 不引入第二 JS 引擎；壳立项另见 `XY-PLAN-010`；
- ~~旧 `xy-*` 是长期保留为内部 crate 还是合并进 `xy-reader-platform`~~ **已由 `XY-ADR-0012` 关闭并经 `XY-ADR-0015` 修订时点**：G0-A 前保留为 `EngineBackend::Legacy` 回退与词典/订阅现状实现；G0-A Go 后在 E6-M5-5 按 `XY-PLAN-013 §10.1`/`XY-PLAN-014（补充 2）` 删除/收拢，1.0 不保留运行时 `Legacy`；G0-A No-Go 则停止 M5 并按原路径以 `Legacy` 发布 1.0；
- ~~搜索/换源/书源校验的线程、并发、超时与即时上前端模型~~ **已由 `XY-ADR-0020` 关闭设计口径（2026-12-31），实现按 `XY-PLAN-030` 分阶段**：Phase 0（`XY-IMPL-087`）落契约/策略/预算纯函数；Phase 1（`XY-IMPL-090`）落引擎侧 `SourceEngine::search_session`（固定 `C_eff` worker 从队列取源、软截止 `Running→Draining→Paused`、父取消 `Stopped`、即时 `Result` 事件、有界结果队列+独立原子计数、`RequestClass` host gate Search 5/Check 2/Download 1、超时诊断映射、旧 `search_batch` shim）；Phase 2（`XY-IMPL-091`）落 `xy-reader-app` 权威 `SearchSession`/`SearchSessionTask`（暂停可继续且防连点、停止终态不可继续、新搜索替换取消旧令牌）、`SearchState` 的 Draining/Paused/Stopped 投影、Native/Composite 真 `search_books_session` 接线、`SyncSource::search_session` 仅在显式 `ctx.timeout_ms` 时覆盖选项超时、桌面单专用线程 `xy-search-lane`（任务队列 2/事件队列 256）与 16ms 合并刷新、`SearchUi` 继续/停止回调及 15s 进度提示；`app.slint=752 ≤760`，未新增 Route/Overlay/global；Phase 3（`XY-IMPL-092`）落 `BookSwitchSession/BookSwitchSearchTask/BookSwitchEnrichTask` 首轮 15s/60s、deferred 自动第二轮 25s/30s、暂停继续防连点/停止终态不可继续、候选即时显示与补齐按 `detail_key` 合并/剔除当前书/失败不重试/随会话取消，桌面 `switch_enrich.rs` 固定 8 线程共享许可池（补齐与 `verify_runner` 共用，队列 32/结果 256）、搜索/换源共用单 lane、候选行 `set_row_data` 合并、`ReaderUi/ReaderPage` 继续/停止与“详情待补齐”标注，`app.slint=756 ≤760`。实测待压测项仍为候选。Phase 4（`XY-IMPL-093`）落 `SourceCheckStage/Status/Result/ProgressSnapshot/ResumeState/Outcome/Event` 与 `BookSourceCheckPort`，引擎 `check_sources_session` 在既有 runtime 用 `JoinSet` 按 `effective_check_concurrency`（桌面 8/低配 4/上限 16）派发不建池，单源 180s 共享预算（静态→搜索/发现→详情含目录→首章正文，静态失败不触网），软截止 600s `Running→Draining→Paused` 仅返回未开始源 keys、取消 `Stopped` 不可继续、每源完成即时事件，`check_http` 直连阶段走 `RequestClass::Check` 每 host gate 2；`xy-reader-app` 新增 `CheckBookSources`/`SourceCheckFeature`（仅 Paused 可继续且防连点、停止终态、仅重试失败项保留通过/取消项）与 `verify_source_with_check`；桌面新增单线程 `xy-source-check-lane`、`SearchUi` 校验状态属性与继续/停止/重试回调、“校验全部”按钮/状态条与行内状态投影（键序不变按行 `set_row_data`）。待压测项保持候选（180s/600s/8·4·16/host gate 2）。Phase 5（`XY-IMPL-094`，`XY-SPEC-003 v2.1`）落：UI 任务池 4/2 + 128 双优先级队列（交互 32/后台 96，满拒绝无 overflow）；`SourceEngine::shared_runtime()` 桌面 2/低配 1（上限 4）被 `SyncSource` 共用不再每桥自建；SQLite 单写 + 文件库只读连接 2/1（WAL/`query_only`）；通用 JS 4/2、词典 JS 独立 2/1 + 250ms 超时缓存回退；有界日志线程 1/1024（trace→debug→info 降级丢弃，桌面技术日志迁移）；下载协调 2/1、队列 64、全局 4 在途、per-host 1 + 400ms 令牌桶（字体下载/导入接入）；WebView sidecar 并发 2/1 可取消门禁；低配统一 `XINGYUE_LOW_MEMORY`。未迁/未验：搜索 lane 1/校验 lane 1/换源补齐 8 仍为固定同步桥线程（内部共用共享 runtime），DB 同步端口未全面 `spawn_blocking`，章节缓存启动维护仍 1 个启动线程。**仍未实现**：JS `java.ajax` 走 Check 门；压测冻结与最终收口（Phase 6）；`SyncSource::search_session` 仍由实例 runtime `block_on`，桌面搜索 lane 尚未完成 Xvfb/Windows 真机 GUI 验证。Phase 6（`XY-IMPL-095`）落 `SourceFailure::with_request` 去 query/fragment/userinfo 并截断 512、`tests/synthetic_scale.rs` 711 源合成计数/暂停恢复测试、`examples/adr0020_phase6_bench.rs` 合成基准（队列 256/512 首结果 11/10ms、计数与聚合完整）并接入 CI 冒烟；结果队列默认容量**冻结 256**；新增 **P6-G1**：`blocking.rs` 同步 HTTP 阻塞池 `(cores*2).clamp(4,16)` 将 24/12 并发档位截为本机 2 核 peak=4（高核最多 16），修复前并发档位不得写成达标；
- Phase 6 遗留问题与收口方案见 [`XY-PLAN-032`](../plan/XY-PLAN-032_XY-PLAN-030遗留问题清单与收口方案_v1.0.md)：P6-01 阻塞池并发截断、P6-02 真实外网/低配/长窗口压测与冻结项、P6-03 GUI/Windows 真机、P6-04 同步桥/DB/启动线程、P6-05 校验期 JS `java.ajax` Check 门、P6-06 基准代表性；收口前不宣称并发档位/冻结项达标。
- `XY-ADR-0020` 待压测冻结项：普通搜索软截止 120s、换源 60s/30s、校验 600s、候选补齐并发 8/30s、源数提示阈值 1000、低配单源是否调整；结果队列容量 256 已按 Phase 6 合成压测冻结（真实外网复核未做），其余实测前只能作为参考默认值，不得写成已达标；
- 源健康冷却是否持久化、是否需要用户可见的源状态页，留待对应切片；
- XY-IR 全量替换 Legado 方言的时机由 `XY-ADR-0008` 后续决策，不在当前切片内。

---

## 11. 变更记录

| 日期 | 版本 | 变更 |
|---|---|---|
| 2026-12-24 | v1.0 | 初版：明确源体系分层、生命周期、规则/JS 沙箱、并发/取消、缓存归属、失败降级、测试与旧引擎迁移路线 |
| 2026-12-25 | v1.0（补充） | 真实源接入准备启动：`XY-PLAN-008 v1.0` 按本文 §9 迁移路线盘点新基线端口/错误缺口 G1～G7，给出取消/超时/结构化失败与 `BookDiscoveryPort` 契约草案、Platform `source_bridge` 适配旧引擎（首期无 JS）、双轨路由与 P0～P4 实施方案；方案评审中，待确认 D1/D2/D3；本文目标架构不变 |
| 2026-12-25 | v1.0（补充） | `XY-PLAN-008` P1/P2 落地同步：§0 更新现状（Core/Data 契约与 Platform `source_bridge` 无 JS 适配器已实现并零外网测试；真实外网/JS/Host 接线未完成）；§5.1 补 `Timeout`/`Unsupported` 分类与 `stage`/`field` 口径（含 `resolve`）；登记 Platform 直接依赖 `{xy-domain, xy-net, xy-source}`（`xy-rule` 传递），Host/UI 仍夹具至 P3；目标架构不变 |
| 2026-12-25 | v1.0（补充） | `XY-PLAN-008` P2b 落地同步：§0 更新生产 `source_bridge` 注入 `QuickJsEvaluator`（3s/64MB、每任务隔离 Runtime）；`Env.cancel` + `StageContext` 注入取消令牌并在规则钩子使用 `eval_js_with_cancel`；字段级 JS 异常经 `JS_SCRIPT_ERROR_PREFIX` 转 `Script`，外层超时/取消优先；Host/UI 仍夹具（P3），真实外网/词典（P4）未完成；目标架构不变 |
| 2026-12-25 | v1.0（补充） | `XY-PLAN-008` P3 落地同步：§0 更新 Host `CompositeBookDiscovery` 双轨发现与 `HostChapterSourceRouter` 三路正文已接入，Core/Feature 友好失败文案与搜索页部分/全部失败+重试落地，本地回环+桌面实测通过（`XY-IMPL-029`）；真实外网/跨平台仍待验证，UI 主线程同步调用在线路径的异步化边界已登记；P4 未开始；目标架构不变 |
| 2026-12-25 | v1.0（补充） | `XY-PLAN-008` P4 落地同步：§0 更新 P1～P4 全部完成（`RealDictionaryExecutor`/`RealFeedFetch`、Host 双轨、直接 `xy-rule` 依赖、回环测试与 `compat-scan` 复核）；§3.5 补真实 RSS/Atom 抓取映射、失败保留与媒体扩展边界；§4.1 补真实词典规则执行口径；真实外网/跨平台与 UI 主线程同步边界保留；目标架构不变 |
| 2026-12-25 | v1.1（E1 文档闸门） | `XY-PLAN-014` E1 关闭冲突：冲3（§4.3 JS 执行边界改为 `XY-ADR-0013` 每线程 1 Runtime/每 job 新 Context/默认 4 线程/超限重建；§6 JS 行同步）、冲4（§5.1 增 `Challenge`/`RateLimited` 两行并同步 `XY-SPEC-003 v1.5`；§5.2 拆分传输层连接重置→`Network` 可重试 与 TLS 握手重置→`Challenge` 不重试）、冲5（§6 更新为三池与线程口径）、冲7（§4.2 指向 `XY-ADR-0012`/`XY-PLAN-013/014` 与 `XY-SPEC-005 v0.2`）、张1（§9 重写为阶段 1 已完成 → 阶段 2 E1–E5/M5；§10 两项未决标由 ADR-0012/0013 关闭）、张3（§7 Cookie 行与注：按源会话 CookieJar 仅内存、不落盘、不入备份/诊断）；v1.0 移入归档区 |
| 2026-12-25 | v1.1（补充 1） | 按 Legado-with-MD3 开发文档校订接入口径：§4.2 增 MD3 文档对照边界（`@@`/`%%`、XPath/正则、URL options、JS/WebView/登录/扩展字段），指向 `XY-COMPAT-001 v0.5（补充 1）§12.6` 与 `XY-SPEC-005 v0.2（校订 1）§4.1`；同步版本引用；不改变 §0 阶段与 1.0 范围 |
| 2026-12-27 | v1.1（补充 2） | 文档一致性复核：§0 保留 2026-12-25 历史快照并追加 M5-4 后现状更新——M5-1 真实外网 R-1 通过并支撑 G0-A Go；M5-3 词典/订阅迁入新 `xy-reader-rule`/`xy-reader-net` 并删除 `platform::source_bridge`；UI 在线路径已异步化；M5-5 剩余旧四件与 app `test-support` Legacy 退场，M5-7 全量复跑与跨平台/自签证书仍未验证 |
| 2026-12-27 | v1.1（补充 3） | M5-5 旧引擎与 Legacy 退场当前状态同步（`XY-IMPL-056`，`f98d456`，`remote-m5-5.md`）：§0 追加 M5-5 完成事实——词典/订阅新旧差异关闭（0 未解释差异）、`EngineBackend::Legacy` 与 11 个旧 `xy-*` crate 删除、生产与测试装配均 Native-only、`pre-e6-m5` 回退演练通过；M5-7 全量 R-1～R-7 复跑、fixture 私有语料重算、Android NDK 与跨平台/自签证书仍未验证 |
| 2026-12-29 | v1.1（补充 4） | `XY-PLAN-025 v1.1` / `XY-ADR-0019` 缓存归属补充：§7 明确章节正文唯一持久化落点归 `ChapterContentService`、源引擎仅进程内缓存；缓存 key 仍含源/书/章节，增加**同 `book_id` 换源按逻辑章节序号只读回退旧源缓存**的受控例外及来源标识/手动刷新覆盖/禁止跨书错章约束；该例外不适用于规则、搜索、订阅等其它缓存 |
| 2026-12-31 | v1.2 | 按 `XY-ADR-0020` 补充搜索/换源/书源校验模型：§3.2 重写搜索目标流程（并发分档、单源 60s、取消 15s 硬总超时、120s 软截止、即时上前端、原子计数）；新增 §3.2.1 换源两轮/补齐与 §3.2.2 书源校验；§5.2/§5.3 补场景级重试、分轮进度与暂停/停止可见性；§6 重写并发/取消/背压（搜索 lane、共享 runtime、host gate、结果队列与计数分离、DB 读写连接）；§8/§10 补验收与现状差距；v1.1 移入归档区 |
| 2026-12-31 | v1.2（补充） | `XY-PLAN-030` Phase 1 现状同步（`XY-IMPL-090`，`XY-SPEC-003 v1.8`）：§10 改为 Phase 0/1 已落引擎会话/软截止/有界队列/超时诊断/host gate，Phase 2～6 未实施；同步依据升级到 `XY-SPEC-003 v1.8`，不改变目标态条文 |
| 2026-12-31 | v1.2（补充） | `XY-PLAN-030` Phase 6 现状同步（`XY-IMPL-095`）：§10 记录诊断脱敏兜底、711 源合成测试/基准、队列 256 合成冻结、P6-G1 阻塞池并发截断与未验项；规范条文不变 |
| 2027-01-02 | v1.3 | 按 `XY-ADR-0026` 补充 §12 媒体解析归属与平台播放边界；同步 `XY-SPEC-007 v2.2` 与 `XY-PLAN-040 v1.1`；不改变现有源/规则执行语义 |

### XY-ARCH-010 §10 Phase 6 收口现状补充（2026-12-31，`XY-IMPL-096`）

- HTTP 抓取改走 `HttpFetcher::fetch_async` + `RequestGate::enter_async`，移除 HTTP 同步阻塞池；合成 711 源基准 24/12 并发档位峰值 24/12（2 核 debug），P6-G1 合成口径关闭，真实外网未验。
- 校验 JS `java.ajax` 经 `JsRequestClass::Check` 路由到独立 `check_http` 端口（每 host gate 2）；桌面已注入，专项峰值测试待补。
- 搜索页手动暂停贯通引擎 `pause` 令牌与 App `SearchSession`，新增 `SearchSessionBar` 与主按钮只读投影，`app.slint=757`、`ui_gate` 0/0；Xvfb/Windows 真机未验。
- 受控例外保留：校验 lane 1、换源补齐 8 仍为同步桥固定线程；应用层 DB 同步端口未全面 `spawn_blocking`；章节缓存启动维护 1 个一次性线程；真实外网/低配/长窗口压测与基准 P50/P95 未补。

### XY-ARCH-010 §11 WebView 页面执行架构补充（2027-01-01，`XY-ADR-0021`）

- **端口分离**：`xy-reader-model::ports::WebPageFetcher`（页面执行：URL/HTML → 最终 URL/渲染后 HTML/可选脚本结果）与既有 `ChallengePageSolver`（挑战 clearance 回注）独立；`xy-reader-net` 保持 HTTP-only，不依赖平台/WebView；`xy-reader-source` 仅通过端口选择页面取回，不直接引用 `xy-reader-platform`。
- **实现位置**：`xy-reader-platform::browser::assist_control::BrowserAssistControl` 同时实现 `ChallengePageSolver` 与 `WebPageFetcher`，共享开关与 sidecar 并发门禁（桌面 2/低配 1），但方法、缓存与错误路径分离；`apps/browser-assist` 协议在兼容旧 `{url,wait_ms}` 的基础上新增可选 `html`、`script`、`mode` 字段并在输出新增可选 `script_result`。
- **规则/管线接入**：`webView:true` 不再由编译期拒绝，`ruleContent.webJs` 不再作为不支持字段告警；`xy-reader-source` 的 `RequestSpec` 携带 `web_view`/`web_js`，`fetch_spec` 优先走 `WebPageFetcher`（`spawn_blocking` 调用同步端口）并将页面 HTML/脚本结果交回现有解析/替换链路；`webJs` 存在时内容阶段按页面执行处理。
- **JS 宿主**：`xy-reader-js::EnginePorts` 增加可选 `web_page` 端口；`java.webView(html,url,js)`、`webViewGetSource`、`webViewGetOverrideUrl`、`startBrowser`/`startBrowserAwait` 走该端口，`getWebViewUA` 在有端口时返回页面 UA 或默认 UA，`getVerificationCode` 保持显式 `Unsupported`；无端口（Linux/未注入）返回 `webview_unavailable`。
- **错误与观测**：`Unsupported`/`Unavailable`→`SourceErrorKind::Unsupported`（不静默回退 HTTP）；`Timeout`→`SourceErrorKind::Timeout` 且 `timeout_stage=webview`；`Cancelled`→`Cancelled`；`TooLarge`/`Protocol`/`Failed`→不伪造成功并给明确摘要；不记录页面正文/Cookie。
- **状态**：本补充为架构口径；实现与 Windows 真机验收状态以 `XY-IMPL-098` 与 `XY-TEST-005` 后续记录为准，真机未验前不得写达标。

### XY-ARCH-010 §12 媒体解析与平台播放边界补充（2027-01-02，`XY-ADR-0026`）

- **媒体解析分工**：`xy-reader-model` 定义 `MediaResolvePort`/`MediaDescriptor`/`MediaVariant`/`MediaSubtitle` 等纯模型与端口；`xy-reader-net` 负责 RSS/Atom/RDF 解析、`enclosure`/Media RSS 映射、底层 HTTP 与 `HttpFetcher` 实现；`xy-reader-rule`/`xy-reader-js` 负责 `ruleContent`/规则脚本执行；`xy-reader-source` 如需承载 `MediaResolver` 编排，只通过 `xy-reader-model` 端口（如 `HttpFetcher`）与 `xy-reader-rule` 工作，**不得直接依赖 `xy-reader-net`**。
- **组合根职责**：桌面 `composition` 只负责注入网络/规则/源实现并装配 `ReaderAppParts`，不在壳层编写媒体解析业务规则；Feature 不直接调用 `xy-reader-net`/`xy-reader-rule` 实现或播放器 SDK。
- **平台播放岛**：媒体播放/下载/转码归平台岛；`xy-reader-platform::media` 封装 libmpv/FFmpeg，`MediaPlaybackPort` 不携带平台/UI 类型。播放内核自身发起的 HTTP(S) 传输仅限媒体会话，不是通用网络能力、不替代 `xy-reader-net`，其边界与安全约束见 `XY-ARCH-009 §5.1`。
- **数据与进度**：订阅条目 `read_progress` 保持 0–100 百分比；视频/媒体精确位置存 `media_progress`（`position_ms`/`duration_ms`，媒体播放实施阶段随 `0012_create_media_progress` 新增），详见 `XY-SPEC-007 v2.2` 与 `XY-ADR-0026`；当前代码与 schema 未实施。
- **状态**：本补充为架构口径，不改变 `XY-ARCH-009` 中媒体播放能力为 ⬜ 的现状；实现与 Linux/Windows 实机验收前不得标 ✅。
