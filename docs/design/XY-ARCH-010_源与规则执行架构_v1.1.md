# XY-ARCH-010：源与规则执行架构 v1.1

| 项目 | 内容 |
|---|---|
| 编号 | XY-ARCH-010 |
| 版本 | v1.1（补充 1：按 Legado-with-MD3 开发文档校订规则/兼容边界；补充 4：缓存归属与换源旧缓存受控回退，2026-12-29） |
| 日期 | 2026-12-25（2026-12-29 补充缓存归属） |
| 状态 | 现行目标架构；新基线按切片接入，未接部分标 🟡/⬜ |
| 适用范围 | 新基线 `xy-reader-*` 的源、发现、搜索、详情、目录、正文、替换/目录/词典规则、订阅抓取；旧 `xy-source/xy-rule/xy-js/xy-net` 作为迁移来源 |
| 上位依据 | `XY-ARCH-003 v1.1`、`XY-ARCH-007 v2.0`、`XY-ARCH-009 v1.0`、`XY-ADR-0012`、`XY-ADR-0013`、`XY-ADR-0015`、`XY-ARCH-005 v1.2`、`XY-ARCH-004 v1.0` |
| 同步依据 | `XY-COMPAT-001 v0.5（补充 1）`、`XY-SPEC-003 v1.5`、`XY-SPEC-005 v0.2（校订 1）`、`XY-SPEC-007 v2.1`、`XY-ADR-0008`（加注）、`XY-PLAN-006 v1.1`、`XY-PLAN-008 v1.0`、`XY-PLAN-013 v1.0（补充 4）`、`XY-PLAN-014 v1.0（补充 2）` |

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
- 不承诺 WebView 登录态、验证码绕过、RAR、非对称签名（沿用 C3）；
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

### 3.2 搜索流程（目标）

```text
查询 → 选择启用源（按分组/范围）
  → 每个源独立任务（并发上限、独立取消令牌、独立超时）
  → 规则引擎：请求构造 → HTTP → 解析 → 结果归一化
  → 单源结果/错误入聚合器
  → 合并、去重、排序，返回部分成功结果 + 每源错误
  → 写搜索历史/可选缓存（派生数据）
```

- **部分成功**：一个源失败不影响其他源返回；
- 全部失败才返回整体失败，并携带每个源的错误摘要；
- 取消/离开页面后，所有在途源任务停止发起新请求；
- 搜索结果必须归一化为 Core 的 `BookSearchResult`，不得把 HTML/JSON 原始结构带入 Feature。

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
- **MD3 开发文档对照**：`Legado-with-MD3` 开发文档仅作为规则语义与差异发现参考，不自动扩大 1.0 范围；1.0 边界以 `XY-COMPAT-001 v0.5（补充 1）§12.6` 与 `XY-SPEC-005 §4.1` 为准（`@@` 为模板标志、`%%` 为交替取值、XPath/正则按声明范围、URL options `retry/proxy/type` 显式映射或 `Unsupported`，WebView/登录/Rhino 全量互操作/扩展字段不做）；差异按四分类归因，未说明差异不得进入 S-3 通过结论；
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
- **TLS 握手重置 → `Challenge(TlsHandshakeReset)` 不重试**；`Challenge`（403/429/503/HTML 标记/TLS 握手重置）一律不自动重试，`RateLimited` 可退避重试；
- 解析错误、规则错误、4xx 不盲目重试；
- 同一源短时间内连续失败可进入“降级/冷却”状态，降低并发或暂时跳过；冷却后在用户手动刷新或下一次会话恢复；
- 源健康状态是派生读模型，不是用户权威数据；清理缓存/重装不得丢失书源本身。

### 5.3 部分成功与用户可见性

- 多源搜索返回 `items` + `per_source_errors`（或等价结构）；UI 展示“部分源失败”与可定位诊断；
- 详情/目录/正文失败时优先回退到已有缓存并标明“来自缓存”；无缓存则明确错误；
- 不把“源返回空页面”与“源请求失败”都展示为“没有内容”。

---

## 6. 并发、取消与背压

| 工作 | 执行位置 | 规则 |
|---|---|---|
| UI 更新 | UI 主线程 | 禁止网络/JS/大文件/长事务阻塞 |
| 书源抓取 | 受控工作池 | 单个源独立任务；在途源上限可配（基线参考 4） |
| JS 评估 | JS 专用 OS 线程池 | 4–6 线程（默认 4）；每线程独占 1 Runtime、每 job 新建 Context（`XY-ADR-0013`）；超时 3s / 内存 64MB，超限丢线程重建 |
| SQLite | 单写连接 + 读池 | 写串行；busy timeout；网络不包在事务中 |
| 缓存/文件 | 后台任务 | 大文件流式；写失败可降级 |
| 排版/渲染 | 平台排版/渲染任务 | 仅保留最新 generation，旧结果丢弃 |

- 取消令牌支持父子继承：页面退出/切书/新搜索取消旧任务；
- 队列有界，满时拒绝或合并最新请求（如进度写只保留最新）；
- 不建立全局可变单例；并发池由 Host/Platform 注入，Feature 不直接创建线程池。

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
- **性能/资源**：单源超时、队列上限、JS 内存限制、搜索部分成功延迟；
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
